use anchor_lang::{
    prelude::Pubkey,
    solana_program::{
        bpf_loader_upgradeable::{self, UpgradeableLoaderState},
        instruction::{AccountMeta, Instruction},
        system_program,
    },
    AccountDeserialize, InstructionData, ToAccountMetas,
};
use daiim::{constants::*, ProtocolConfig, UpdateConfigParams};
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

fn transaction(
    svm: &LiteSVM,
    signer: &Keypair,
    accounts: Vec<AccountMeta>,
    data: Vec<u8>,
) -> VersionedTransaction {
    let instruction = Instruction::new_with_bytes(daiim::id(), &data, accounts);
    let message = Message::new_with_blockhash(
        &[instruction],
        Some(&signer.pubkey()),
        &svm.latest_blockhash(),
    );
    VersionedTransaction::try_new(VersionedMessage::Legacy(message), &[signer]).unwrap()
}

#[test]
fn updates_global_parameters_only_with_authority_and_valid_values() {
    let authority = Keypair::new();
    let other = Keypair::new();
    let program_id = daiim::id();
    let (config, bump) = Pubkey::find_program_address(&[PROTOCOL_CONFIG_SEED], &program_id);
    let (program_data, _) =
        Pubkey::find_program_address(&[program_id.as_ref()], &bpf_loader_upgradeable::ID);

    let mut svm = LiteSVM::new();
    svm.add_program(
        program_id,
        include_bytes!(concat!(env!("CARGO_TARGET_TMPDIR"), "/../deploy/daiim.so")),
    )
    .unwrap();

    let mut loader_account = svm.get_account(&program_data).unwrap();
    let metadata = bincode::serialize(&UpgradeableLoaderState::ProgramData {
        slot: 0,
        upgrade_authority_address: Some(authority.pubkey()),
    })
    .unwrap();
    loader_account.data[..metadata.len()].copy_from_slice(&metadata);
    svm.set_account(program_data, loader_account).unwrap();

    svm.airdrop(&authority.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&other.pubkey(), 1_000_000_000).unwrap();

    let init = transaction(
        &svm,
        &authority,
        daiim::accounts::InitializeConfig {
            authority: authority.pubkey(),
            program: program_id,
            program_data,
            config,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        daiim::instruction::InitializeConfig {}.data(),
    );
    svm.send_transaction(init).unwrap();

    let update = |svm: &LiteSVM, signer: &Keypair, params: UpdateConfigParams| {
        transaction(
            svm,
            signer,
            daiim::accounts::UpdateConfig {
                authority: signer.pubkey(),
                config,
            }
            .to_account_metas(None),
            daiim::instruction::UpdateConfig { params }.data(),
        )
    };

    let original = svm.get_account(&config).unwrap().data;
    let params = UpdateConfigParams {
        acceptance_period: Some(90),
        commit_period: Some(120),
        reveal_period: Some(30),
        reputation_adjustment_factor: Some(0.5),
        baseline_reputation: Some(20),
        minimum_stake: Some(0),
        exit_reputation_threshold_ratio: Some(0.25),
        slash_fraction: Some(0.2),
        repeat_offense_count: Some(4),
        repeat_offense_window: Some(8),
    };

    let tx = update(&svm, &other, params.clone());
    let failure = svm.send_transaction(tx).unwrap_err();
    assert!(failure
        .meta
        .logs
        .iter()
        .any(|log| log.contains("Unauthorized")));
    assert_eq!(svm.get_account(&config).unwrap().data, original);

    let tx = update(&svm, &authority, params);
    svm.send_transaction(tx).unwrap();
    let tx = update(
        &svm,
        &authority,
        UpdateConfigParams {
            commit_period: Some(180),
            ..Default::default()
        },
    );
    svm.send_transaction(tx).unwrap();

    let account = svm.get_account(&config).unwrap();
    let updated = ProtocolConfig::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(updated.authority, authority.pubkey());
    assert_eq!(updated.bump, bump);
    assert_eq!(updated.acceptance_period, 90);
    assert_eq!(updated.commit_period, 180);
    assert_eq!(updated.reveal_period, 30);
    assert_eq!(updated.reputation_adjustment_factor, 0.5);
    assert_eq!(updated.baseline_reputation, 20);
    assert_eq!(updated.minimum_stake, 0);
    assert_eq!(updated.exit_reputation_threshold_ratio, 0.25);
    assert_eq!(updated.slash_fraction, 0.2);
    assert_eq!(updated.repeat_offense_count, 4);
    assert_eq!(updated.repeat_offense_window, 8);

    let invalid_updates = [
        (
            UpdateConfigParams {
                acceptance_period: Some(0),
                ..Default::default()
            },
            "InvalidPhaseDuration",
        ),
        (
            UpdateConfigParams {
                commit_period: Some(-1),
                ..Default::default()
            },
            "InvalidPhaseDuration",
        ),
        (
            UpdateConfigParams {
                reveal_period: Some(i64::MAX),
                ..Default::default()
            },
            "InvalidPhaseDuration",
        ),
        (
            UpdateConfigParams {
                reputation_adjustment_factor: Some(f64::INFINITY),
                ..Default::default()
            },
            "InvalidParameter",
        ),
        (
            UpdateConfigParams {
                reputation_adjustment_factor: Some(-1.0),
                ..Default::default()
            },
            "InvalidParameter",
        ),
        (
            UpdateConfigParams {
                baseline_reputation: Some(0),
                ..Default::default()
            },
            "InvalidBaselineReputation",
        ),
        (
            UpdateConfigParams {
                baseline_reputation: Some(101),
                ..Default::default()
            },
            "InvalidBaselineReputation",
        ),
        (
            UpdateConfigParams {
                exit_reputation_threshold_ratio: Some(-0.5),
                ..Default::default()
            },
            "InvalidRatio",
        ),
        (
            UpdateConfigParams {
                slash_fraction: Some(1.1),
                ..Default::default()
            },
            "InvalidRatio",
        ),
        (
            UpdateConfigParams {
                repeat_offense_count: Some(0),
                ..Default::default()
            },
            "InvalidRepeatOffenseSettings",
        ),
        (
            UpdateConfigParams {
                repeat_offense_window: Some(3),
                ..Default::default()
            },
            "InvalidRepeatOffenseSettings",
        ),
    ];

    for (mut params, expected_error) in invalid_updates {
        params.minimum_stake = Some(100);
        let tx = update(&svm, &authority, params);
        let failure = svm.send_transaction(tx).unwrap_err();
        assert!(failure
            .meta
            .logs
            .iter()
            .any(|log| log.contains(expected_error)));
        assert_eq!(svm.get_account(&config).unwrap().data, account.data);
    }
}
