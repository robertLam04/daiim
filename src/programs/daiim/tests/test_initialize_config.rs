use anchor_lang::{
    prelude::{Pubkey, Space},
    solana_program::{
        bpf_loader_upgradeable::{self, UpgradeableLoaderState},
        instruction::Instruction,
        system_program,
    },
    AccountDeserialize, InstructionData, ToAccountMetas,
};
use daiim::{constants::*, state::ProtocolConfig};
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

#[test]
fn only_upgrade_authority_can_initialize_global_config_once() {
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

    // LiteSVM loads programs with no upgrade authority. Reproduce an upgradeable deployment.
    let mut loader_account = svm.get_account(&program_data).unwrap();
    let metadata = bincode::serialize(&UpgradeableLoaderState::ProgramData {
        slot: 0,
        upgrade_authority_address: Some(authority.pubkey()),
    })
    .unwrap();
    loader_account.data[..metadata.len()].copy_from_slice(&metadata);
    svm.set_account(program_data, loader_account.clone())
        .unwrap();

    // A different upgradeable program's metadata must not authorize initialization.
    let unrelated_program_data = Pubkey::new_unique();
    let unrelated_metadata = bincode::serialize(&UpgradeableLoaderState::ProgramData {
        slot: 0,
        upgrade_authority_address: Some(other.pubkey()),
    })
    .unwrap();
    loader_account.data[..unrelated_metadata.len()].copy_from_slice(&unrelated_metadata);
    svm.set_account(unrelated_program_data, loader_account)
        .unwrap();

    svm.airdrop(&authority.pubkey(), 1_000_000_000).unwrap();
    svm.airdrop(&other.pubkey(), 1_000_000_000).unwrap();

    let transaction = |svm: &LiteSVM, signer: &Keypair, program_data: Pubkey| {
        let instruction = Instruction::new_with_bytes(
            program_id,
            &daiim::instruction::InitializeConfig {}.data(),
            daiim::accounts::InitializeConfig {
                authority: signer.pubkey(),
                program: program_id,
                program_data,
                config,
                system_program: system_program::ID,
            }
            .to_account_metas(None),
        );
        let message = Message::new_with_blockhash(
            &[instruction],
            Some(&signer.pubkey()),
            &svm.latest_blockhash(),
        );
        VersionedTransaction::try_new(VersionedMessage::Legacy(message), &[signer]).unwrap()
    };

    let tx = transaction(&svm, &other, program_data);
    let failure = svm.send_transaction(tx).unwrap_err();
    assert!(failure
        .meta
        .logs
        .iter()
        .any(|log| log.contains("Unauthorized")));
    assert!(svm.get_account(&config).is_none());

    let tx = transaction(&svm, &other, unrelated_program_data);
    let failure = svm.send_transaction(tx).unwrap_err();
    assert!(failure
        .meta
        .logs
        .iter()
        .any(|log| log.contains("Unauthorized")));
    assert!(svm.get_account(&config).is_none());

    let tx = transaction(&svm, &authority, program_data);
    svm.send_transaction(tx).unwrap();

    let account = svm.get_account(&config).unwrap();
    assert_eq!(account.owner, program_id);
    assert_eq!(account.data.len(), 8 + ProtocolConfig::INIT_SPACE);
    let initialized = ProtocolConfig::try_deserialize(&mut account.data.as_slice()).unwrap();
    assert_eq!(initialized.authority, authority.pubkey());
    assert_eq!(initialized.acceptance_period, DEFAULT_ACCEPTANCE_PERIOD);
    assert_eq!(initialized.commit_period, DEFAULT_COMMIT_PERIOD);
    assert_eq!(initialized.reveal_period, DEFAULT_REVEAL_PERIOD);
    assert_eq!(
        initialized.reputation_adjustment_factor,
        DEFAULT_REPUTATION_ADJUSTMENT_FACTOR
    );
    assert_eq!(initialized.baseline_reputation, DEFAULT_BASELINE_REPUTATION);
    assert_eq!(initialized.minimum_stake, DEFAULT_MINIMUM_STAKE);
    assert_eq!(
        initialized.exit_reputation_threshold_ratio,
        DEFAULT_EXIT_REPUTATION_THRESHOLD_RATIO
    );
    assert_eq!(initialized.slash_fraction, DEFAULT_SLASH_FRACTION);
    assert_eq!(
        initialized.repeat_offense_count,
        DEFAULT_REPEAT_OFFENSE_COUNT
    );
    assert_eq!(
        initialized.repeat_offense_window,
        DEFAULT_REPEAT_OFFENSE_WINDOW
    );
    assert_eq!(initialized.bump, bump);

    svm.expire_blockhash();
    let tx = transaction(&svm, &authority, program_data);
    assert!(svm.send_transaction(tx).is_err());
    assert_eq!(svm.get_account(&config).unwrap().data, account.data);
}
