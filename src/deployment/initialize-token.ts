import { readFile } from "node:fs/promises";
import {
    appendTransactionMessageInstructions,
    assertIsTransactionWithBlockhashLifetime,
    assertIsTransactionWithinSizeLimit,
    createKeyPairSignerFromBytes,
    createSolanaRpc,
    createSolanaRpcSubscriptions,
    createTransactionMessage,
    getSignatureFromTransaction,
    pipe,
    sendAndConfirmTransactionFactory,
    setTransactionMessageFeePayerSigner,
    setTransactionMessageLifetimeUsingBlockhash,
    signTransactionMessageWithSigners,
    type Instruction,
} from "@solana/kit";
import { getCreateAccountInstruction } from "@solana-program/system";
import {
    extension,
    findAssociatedTokenPda,
    getCreateAssociatedTokenIdempotentInstructionAsync,
    getInitializeMetadataPointerInstruction,
    getInitializeMint2Instruction,
    getInitializeMintCloseAuthorityInstruction,
    getInitializeTokenMetadataInstruction,
    getMintSize,
    getMintToCheckedInstruction,
    TOKEN_2022_PROGRAM_ADDRESS,
} from "@solana-program/token-2022";

const TOKEN_NAME = "DAiIM";
const TOKEN_SYMBOL = "DAIIM";
const TOKEN_DECIMALS = 6;

export interface TokenInitializationOptions {
    rpcUrl: string;
    rpcSubscriptionsUrl: string;
    authorityKeypairPath: string;
    mintKeypairPath: string;
    metadataUri: string;
    initialSupply?: string;
}

async function loadSigner(path: string) {
    const bytes: unknown = JSON.parse(await readFile(path, "utf8"));
    if (
        !Array.isArray(bytes) ||
        bytes.length !== 64 ||
        !bytes.every((byte) => Number.isInteger(byte) && byte >= 0 && byte <= 255)
    ) {
        throw new Error(`Invalid Solana keypair file: ${path}`);
    }
    return createKeyPairSignerFromBytes(Uint8Array.from(bytes));
}

function toBaseUnits(amount: string): bigint {
    if (!/^\d+(\.\d{1,6})?$/.test(amount)) {
        throw new Error("Initial supply must be non-negative with at most six decimal places.");
    }

    const [whole, fraction = ""] = amount.split(".");
    const baseUnits = BigInt(whole) * 10n ** BigInt(TOKEN_DECIMALS)
        + BigInt(fraction.padEnd(TOKEN_DECIMALS, "0"));

    if (baseUnits > (1n << 64n) - 1n) {
        throw new Error("Initial supply exceeds the Token-2022 mint supply limit.");
    }
    return baseUnits;
}

/** Creates the DAiIM mint, metadata, treasury ATA and initial supply atomically. */
export async function initializeToken(options: TokenInitializationOptions) {
    const metadataUri = options.metadataUri.trim();
    if (!metadataUri) {
        throw new Error("A token metadata URI is required.");
    }

    const amount = toBaseUnits(options.initialSupply ?? "0");
    const [authority, mint] = await Promise.all([
        loadSigner(options.authorityKeypairPath),
        loadSigner(options.mintKeypairPath),
    ]);

    if (authority.address === mint.address) {
        throw new Error("The mint and authority must use different keypairs.");
    }

    const rpc = createSolanaRpc(options.rpcUrl);
    const rpcSubscriptions = createSolanaRpcSubscriptions(options.rpcSubscriptionsUrl);
    const existing = await rpc.getAccountInfo(mint.address, {
        commitment: "confirmed",
        encoding: "base64",
    }).send();
    if (existing.value !== null) {
        throw new Error(`Mint address ${mint.address} already exists on this network.`);
    }

    const metadataPointer = extension("MetadataPointer", {
        authority: authority.address,
        metadataAddress: mint.address,
    });
    const mintCloseAuthority = extension("MintCloseAuthority", {
        closeAuthority: authority.address,
    });
    const metadata = extension("TokenMetadata", {
        updateAuthority: authority.address,
        mint: mint.address,
        name: TOKEN_NAME,
        symbol: TOKEN_SYMBOL,
        uri: metadataUri,
        additionalMetadata: new Map<string, string>(),
    });

    // Allocate the fixed-size mint extensions first and fund the full size after
    // the variable-length metadata extension is initialized.
    const mintSpace = BigInt(getMintSize([metadataPointer, mintCloseAuthority]));
    const finalMintSpace = BigInt(getMintSize([metadataPointer, mintCloseAuthority, metadata]));
    const mintRent = await rpc.getMinimumBalanceForRentExemption(finalMintSpace).send();

    const [treasury] = await findAssociatedTokenPda({
        mint: mint.address,
        owner: authority.address,
        tokenProgram: TOKEN_2022_PROGRAM_ADDRESS,
    });

    const instructions: Instruction[] = [
        getCreateAccountInstruction({
            payer: authority,
            newAccount: mint,
            lamports: mintRent,
            space: mintSpace,
            programAddress: TOKEN_2022_PROGRAM_ADDRESS,
        }),
        getInitializeMetadataPointerInstruction({
            mint: mint.address,
            authority: authority.address,
            metadataAddress: mint.address,
        }),
        getInitializeMintCloseAuthorityInstruction({
            mint: mint.address,
            closeAuthority: authority.address,
        }),
        getInitializeMint2Instruction({
            mint: mint.address,
            decimals: TOKEN_DECIMALS,
            mintAuthority: authority.address,
            freezeAuthority: null,
        }),
        getInitializeTokenMetadataInstruction({
            metadata: mint.address,
            updateAuthority: authority.address,
            mint: mint.address,
            mintAuthority: authority,
            name: TOKEN_NAME,
            symbol: TOKEN_SYMBOL,
            uri: metadataUri,
        }),
        await getCreateAssociatedTokenIdempotentInstructionAsync({
            payer: authority,
            ata: treasury,
            owner: authority.address,
            mint: mint.address,
            tokenProgram: TOKEN_2022_PROGRAM_ADDRESS,
        }),
    ];

    if (amount > 0n) {
        instructions.push(getMintToCheckedInstruction({
            mint: mint.address,
            token: treasury,
            mintAuthority: authority,
            amount,
            decimals: TOKEN_DECIMALS,
        }));
    }

    const { value: latestBlockhash } = await rpc.getLatestBlockhash({ commitment: "confirmed" }).send();
    const message = pipe(
        createTransactionMessage({ version: 0 }),
        (message) => setTransactionMessageFeePayerSigner(authority, message),
        (message) => setTransactionMessageLifetimeUsingBlockhash(latestBlockhash, message),
        (message) => appendTransactionMessageInstructions(instructions, message),
    );

    const transaction = await signTransactionMessageWithSigners(message);
    assertIsTransactionWithBlockhashLifetime(transaction);
    assertIsTransactionWithinSizeLimit(transaction);
    const signature = getSignatureFromTransaction(transaction);
    const sendAndConfirm = sendAndConfirmTransactionFactory({ rpc, rpcSubscriptions });
    await sendAndConfirm(transaction, { commitment: "confirmed" });

    return {
        mintAddress: mint.address,
        treasuryAddress: treasury,
        authorityAddress: authority.address,
        tokenProgram: TOKEN_2022_PROGRAM_ADDRESS,
        decimals: TOKEN_DECIMALS,
        initialSupplyBaseUnits: amount.toString(),
        signature,
    };
}

const usage = "Usage: node initialize-token.ts <rpc-url> <websocket-url> <authority-keypair> <mint-keypair> <metadata-uri> [initial-supply]";

if (import.meta.main) {
    const args = process.argv.slice(2);
    if (args.length === 1 && args[0] === "--help") {
        console.log(usage);
    } else if (args.length < 5 || args.length > 6) {
        console.error(usage);
        process.exitCode = 1;
    } else {
        const [rpcUrl, rpcSubscriptionsUrl, authorityKeypairPath, mintKeypairPath, metadataUri, initialSupply] = args;
        try {
            const result = await initializeToken({
                rpcUrl,
                rpcSubscriptionsUrl,
                authorityKeypairPath,
                mintKeypairPath,
                metadataUri,
                initialSupply,
            });
            console.log(JSON.stringify(result, null, 2));
        } catch (error) {
            console.error(error);
            process.exitCode = 1;
        }
    }
}
