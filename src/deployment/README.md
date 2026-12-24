# DAiIM deployment

The deployment workflow will automate token creation, Anchor program deployment,
and global protocol configuration for each Solana network.

## Planned structure

```text
src/
├── programs/
├── crates/
├── deployment/
│   ├── README.md
│   ├── tsconfig.json
│   ├── deploy.ts
│   ├── initialize-token.ts
│   ├── initialize-config.ts
│   └── environments/
│       ├── localnet.json
│       └── devnet.json
└── Anchor.toml
```

- `initialize-token.ts` creates the DAiIM Token-2022 mint, metadata, treasury token account and initial supply.
- `deploy.ts` will coordinate the build, program deployment and initialization steps.
- `initialize-config.ts` will associate the deployed program with the DAiIM mint and configure global protocol parameters.
- `environments/` will record environment-specific deployment settings and public mint addresses.

The token initialization script is available now. The remaining workflow files are planned.

## Initialize the token

The script uses [Solana Kit](https://solana.com/developers/docs/clients/official/javascript)
and the generated [Token-2022 instructions](https://solana.com/developers/docs/tokens/extensions/metadata).
It creates a six-decimal token named DAiIM (`DAIIM`) with metadata stored on the mint itself.
The supplied authority pays for account creation, controls minting and metadata updates,
and receives the initial supply. Mint creation, metadata initialization, treasury account
creation and optional initial issuance are submitted in one transaction.
The mint also includes the MintCloseAuthority extension, allowing the supplied
authority to close the mint and recover its SOL deposit once its total supply is zero.

### Prerequisites

- Node.js 24.2 or later and npm.
- Solana CLI.
- A public JSON metadata URI for the DAiIM token.

From the repository root, install the script's dependencies and TypeScript compiler
and run the type check in the deployment directory:

```sh
cd src/deployment
npm install --no-save --package-lock=false @solana/kit@8.7.0 @solana-program/token-2022@0.21.0 @solana-program/system@0.16.0 typescript@6.0.3 @types/node@26.6.12
npx tsc --noEmit
```

### Start the local network (localnet only)

Surfpool provides a local Solana network that executes transactions and stores the
resulting accounts. This lets us create and test the DAiIM mint using local test SOL.
The `--no-deploy` option skips automatic deployment of the DAiIM Anchor program.
Mint setup uses Solana's existing System, Token-2022 and Associated Token programs.

From `src/`, start Surfpool in a separate terminal:

```sh
surfpool start --no-deploy
```

### Create the authority and mint keypairs

The authority keypair signs transactions, controls minting and metadata updates,
and can close the mint. The mint keypair determines the token's mint address.

Create both keypairs outside the repository. For devnet, run:

```sh
mkdir -p ~/.config/solana/daiim/devnet
solana-keygen new --outfile ~/.config/solana/daiim/devnet/authority.json
solana-keygen new --outfile ~/.config/solana/daiim/devnet/mint.json
```

For localnet, replace `devnet` with `localnet` in these paths.
Keep the keypair files private and use their paths in the initialization script.

### Fund the authority wallet

The authority wallet pays the transaction fee and the rent-exempt SOL deposits
required to create the mint and its associated token account. Fund the wallet
corresponding to the authority keypair supplied to the initialization script.

#### Localnet

The airdrop credits the wallet with two test SOL on the local network.
`solana-keygen pubkey` obtains the public address from the authority's existing
keypair file.

From `src/deployment`, retrieve the public address of your authority keypair:

```sh
solana-keygen pubkey /path/to/authority.json
```

Replace `YOUR_AUTHORITY_ADDRESS` with the returned address:

```sh
solana airdrop 2 YOUR_AUTHORITY_ADDRESS --url localhost
```

#### Devnet

1. Install the [Phantom Wallet browser extension](https://phantom.com/download) and create or import a wallet.
2. Click the three dots next to **Tokens** and go to **Wallet Settings** > **Developer Settings**.
3. Enable **Testnet Mode** and select **Solana Devnet**.
4. Copy your Solana wallet address from Phantom.
5. Visit the [Solana Faucet](https://faucet.solana.com/), link your GitHub account, paste your wallet address and request an airdrop.
6. Check your wallet's Devnet SOL balance in Phantom or use the Solana CLI:

```sh
solana balance YOUR_SOLANA_WALLET_ADDRESS --url devnet
```

Replace `YOUR_SOLANA_WALLET_ADDRESS` with the address copied from Phantom.
The funded address must match the public key of the authority keypair used by the script.

### Create the DAiIM mint on a local Solana network

Run the token initialization script from `src/deployment`. Replace the keypair paths
and metadata URI with the values for your local deployment.

```sh
DAIIM_METADATA_URI="https://your-domain.example/daiim.json"
node initialize-token.ts \
  http://127.0.0.1:8899 ws://127.0.0.1:8900 \
  /path/to/authority.json /path/to/mint.json \
  "$DAIIM_METADATA_URI" 1000
```

The script accepts the following positional arguments in order.

| Argument | Purpose |
| --- | --- |
| `http://127.0.0.1:8899` | HTTP RPC endpoint used to query the local network and submit transactions. |
| `ws://127.0.0.1:8900` | WebSocket endpoint used to track transaction confirmation. |
| `/path/to/authority.json` | Keypair that signs and pays for initialization, controls minting and metadata, and receives the initial supply. |
| `/path/to/mint.json` | Separate keypair whose public key determines the DAiIM mint address. |
| `$DAIIM_METADATA_URI` | Public URI pointing to the token's off-chain JSON metadata. Replace the example with your actual URI. Github is fine for development, later want to host this on permanent storage such as IPFS |
| `1000` | Optional initial supply in DAiIM tokens. With six decimals, 1,000 tokens equal 1,000,000,000 base units. The default is zero. |

The script prints the mint address, treasury token account address and confirmed
transaction signature.

### Create the DAiIM mint on devnet

From `src/deployment`, run the following command with your funded devnet authority keypair, new mint keypair and public metadata URI:

```sh
DAIIM_METADATA_URI="https://your-domain.example/daiim.json"
node initialize-token.ts \
  https://api.devnet.solana.com wss://api.devnet.solana.com \
  /path/to/authority.json /path/to/mint.json \
  "$DAIIM_METADATA_URI" 1000
```

This example issues an initial supply of 1,000 DAiIM tokens. Replace the metadata
URI and keypair paths with your deployment values.

The script rejects an existing mint address to prevent accidentally issuing supply
twice. Keep the keypair files outside version control and record the public mint address
for protocol configuration.

## Close a DAiIM mint

The Token-2022 MintCloseAuthority extension lets the designated close authority
close the mint when its total supply reaches zero and recover the SOL deposited
for its account storage. This is useful for cleaning up experimental mints during
development. See the [Solana mint closure guide](https://solana.com/developers/docs/tokens/extensions/close-mint).

Set the network, mint address, treasury token account address and authority keypair
for the mint you intend to close. The initialization script prints the mint and
treasury addresses.

```sh
CLUSTER=devnet
MINT_ADDRESS="YOUR_MINT_ADDRESS"
TREASURY_ADDRESS="YOUR_TREASURY_TOKEN_ACCOUNT_ADDRESS"
AUTHORITY_KEYPAIR="/path/to/authority.json"
```

For a local deployment, set `CLUSTER=localhost`.

### Burn the remaining token supply

First, check the mint's total supply:

```sh
spl-token --url "$CLUSTER" --program-2022 supply "$MINT_ADDRESS"
```

If the entire remaining supply is held in the treasury account, burn it:

```sh
spl-token --url "$CLUSTER" --program-2022 \
  --fee-payer "$AUTHORITY_KEYPAIR" \
  burn "$TREASURY_ADDRESS" ALL --owner "$AUTHORITY_KEYPAIR"
```

Burning permanently destroys the tokens. If tokens have been distributed to other
holders, their remaining balances must also be burned by the respective authorized
account owners before closing the mint. Check the total supply again and confirm
that it is zero.

### Close the mint and recover its SOL deposit

The mint's close authority must sign the closure transaction. Our initialization
script assigns the supplied authority to this role.

```sh
spl-token --url "$CLUSTER" --program-2022 \
  --fee-payer "$AUTHORITY_KEYPAIR" \
  close-mint "$MINT_ADDRESS" \
  --close-authority "$AUTHORITY_KEYPAIR" \
  --recipient "$(solana-keygen pubkey "$AUTHORITY_KEYPAIR")"
```

The recipient wallet receives the mint account's remaining SOL. Use mint closure
for unused experimental mints. Any DAiIM deployment referencing a closed mint will
need to be reconfigured or recreated before it can use another token.

## Program deployment

From the repository root:

```sh
cd src
anchor build
anchor test
anchor program deploy --provider.cluster localnet
```

For devnet, use `--provider.cluster devnet` with the deployment wallet configured in
`Anchor.toml` or passed through the CLI's wallet option.

The planned deployment workflow will create or verify the token mint, deploy the
program, initialize the global configuration with the mint address, apply any
environment-specific parameters using `update_config`, and save the public deployment
addresses. The mint-aware configuration initialization and workflow automation are
still to be implemented.

See the [Anchor CLI deployment reference](https://www.anchor-lang.com/docs/references/cli)
for program deployment and upgrade commands.
