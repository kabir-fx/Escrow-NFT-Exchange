import { mplCore } from '@metaplex-foundation/mpl-core'
import {
  signerIdentity,
  createSignerFromKeypair,
} from '@metaplex-foundation/umi'
import { createUmi } from '@metaplex-foundation/umi-bundle-defaults'
import { irysUploader } from '@metaplex-foundation/umi-uploader-irys'
import fs from 'fs'

import {
  address,
  Blockhash,
  createSolanaClient,
  createTransaction,
  generateKeyPairSigner,
  Instruction,
  lamports,
  KeyPairSigner,
  signTransactionMessageWithSigners,
  Address,
  getProgramDerivedAddress,
} from 'gill'
import { describe, it, expect, beforeAll } from 'vitest'

import { MPL_CORE_PROGRAM_ID } from "@metaplex-foundation/mpl-core";

// @ts-ignore
import { loadKeypairSignerFromFile } from 'gill/node'
import { getCreateCoreAssetInstruction, getCreateCoreCollectionInstruction, getMakeOfferInstructionAsync, getTakeOfferInstruction, getRefundOfferInstruction } from '../dist/js-client'

const SYSTEM_PROGRAM_ADDRESS = address("11111111111111111111111111111111");
const PROGRAM_ID = address("BBqERt2ek56J2huz6QdE8qBhpuqLVEnsw1GMeWd6U4iv");

const { rpc, sendAndConfirmTransaction } = createSolanaClient({ urlOrMoniker: process.env.ANCHOR_PROVIDER_URL! || 'https://api.devnet.solana.com' })
export const ONE_SOL = lamports(1n * 1_000_000_000n);

const umi = createUmi('https://api.devnet.solana.com')
  .use(mplCore())
  .use(
    irysUploader({
      address: 'https://devnet.irys.xyz',
    })
  );

// Global test fixtures
let alice: KeyPairSigner    // User creating the offer for NFT exchange
let bob: KeyPairSigner      // User accepting the offer

describe('core-nft-blueprint', () => {
  // ===== ONE-TIME SETUP =====
  beforeAll(async () => {
    // Setup wallets
    const walletPath = process.env.ANCHOR_WALLET || '~/.config/solana/id.json'
    alice = await loadKeypairSignerFromFile(walletPath)
    bob = await generateKeyPairSigner();

    // Transfer SOL from alice to bob
    const transferIx = {
      programAddress: SYSTEM_PROGRAM_ADDRESS,
      accounts: [
        // signer + writable
        { address: alice.address, role: 3 },
        // writable
        { address: bob.address, role: 1 },
      ],
      // transfer instruction discriminator
      data: new Uint8Array([
        2, 0, 0, 0,
        ...new Uint8Array(new BigUint64Array([lamports(10_000_000n)]).buffer),
      ]),
    };

    await sendAndConfirm({ ix: transferIx, payer: alice });

    // Setup UMI signer
    const resolvedWalletPath = walletPath.replace(/^~\//, `${process.env.HOME}/`)
    const secret = JSON.parse(fs.readFileSync(resolvedWalletPath, 'utf8'))
    const umiKeypair = umi.eddsa.createKeypairFromSecretKey(new Uint8Array(secret))
    const umiSigner = createSignerFromKeypair(umi, umiKeypair)
    umi.use(signerIdentity(umiSigner))
  })

  // ===== BASIC SETUP TESTS =====
  describe('Basic Setup', () => {
    it('should have wallets funded', async () => {
      expect(alice).toBeDefined();
      expect(bob).toBeDefined();
    });
  });

  // ===== OFFER MANAGEMENT TESTS =====
  describe('Offer Management', () => {
    let collection: KeyPairSigner
    let asset: KeyPairSigner
    let offerId: bigint
    let escrowAccountAddress: string
    let offerMetadataAddress: Address

    beforeAll(async () => {
      // Create collection and asset for all offer tests
      collection = await generateKeyPairSigner();

      // Simple collection creation without metadata
      const createCollectionIx = getCreateCoreCollectionInstruction({
        collection,
        payer: alice,
        updateAuthority: address(umi.identity.publicKey),
        systemProgram: address('11111111111111111111111111111111'),
        mplCoreProgram: address(MPL_CORE_PROGRAM_ID),
        args: {
          name: "Test Collection",
          uri: "https://example.com/collection", // Simple URI
        }
      });

      await sendAndConfirm({ ix: createCollectionIx, payer: alice });

      // Create asset
      asset = await generateKeyPairSigner();
      const createAssetIx = getCreateCoreAssetInstruction({
        asset: asset,
        collection: collection.address,
        authority: undefined,
        payer: alice,
        owner: undefined,
        updateAuthority: undefined,
        systemProgram: SYSTEM_PROGRAM_ADDRESS,
        mplCoreProgram: address(MPL_CORE_PROGRAM_ID),
        args: {
          name: "Test Asset",
          uri: "https://example.com/asset", // Simple URI
        }
      });

      await sendAndConfirm({ ix: createAssetIx, payer: alice });
    });

    it('should create collection and asset', async () => {
      expect(collection).toBeDefined();
      expect(asset).toBeDefined();
    });

    it('should make an offer', async () => {
      offerId = BigInt(Math.floor(Math.random() * 1_000_000_000_000));
      const requestedSolAmount = 1_000_000n;

      const ix = await getMakeOfferInstructionAsync({
        maker: alice,
        collection: address(collection.address),
        asset: address(asset.address),
        id: offerId,
        requestedSolAmount
      })

      const signature = await sendAndConfirm({ ix, payer: alice })

      // Store addresses for other tests
      escrowAccountAddress = ix.accounts[4]?.address;

      // Derive offer metadata PDA
      const [offerMetadata] = await getProgramDerivedAddress({
        programAddress: PROGRAM_ID,
        seeds: [
          new TextEncoder().encode("offer"),
          new Uint8Array(new BigUint64Array([offerId]).buffer),
        ],
      });
      offerMetadataAddress = offerMetadata;

      expect(signature).toBeDefined()
      console.log('Make offer signature:', signature);
      console.log('View Transaction on Solana Explorer');
      console.log(`https://explorer.solana.com/tx/${signature}?cluster=devnet`);
    });

    it('should take an offer', async () => {
      // Derive the escrow account address
      const [escrowAccount] = await getProgramDerivedAddress({
        programAddress: PROGRAM_ID,
        seeds: [
          new TextEncoder().encode("escrow"),
          new Uint8Array(new BigUint64Array([offerId]).buffer),
        ],
      });

      const ix = getTakeOfferInstruction({
        taker: bob,
        maker: alice.address,
        asset: address(asset.address),
        collection: collection.address,
        escrowAccount,
        offerMetadata: offerMetadataAddress,
        systemProgram: SYSTEM_PROGRAM_ADDRESS,
      })

      const signature = await sendAndConfirm({ ix, payer: bob });

      expect(signature).toBeDefined();
      console.log('Take offer signature:', signature);
      console.log('View Transaction on Solana Explorer');
      console.log(`https://explorer.solana.com/tx/${signature}?cluster=devnet`);
    });
  });

  // ===== REFUND OFFER TESTS =====
  describe('Refund Offer', () => {
    let collection: KeyPairSigner
    let asset: KeyPairSigner
    let offerId: bigint
    let escrowAccountAddress: string
    let offerMetadataAddress: Address

    beforeAll(async () => {
      // Create fresh collection and asset for refund test
      collection = await generateKeyPairSigner();

      const createCollectionIx = getCreateCoreCollectionInstruction({
        collection,
        payer: alice,
        updateAuthority: address(umi.identity.publicKey),
        systemProgram: address('11111111111111111111111111111111'),
        mplCoreProgram: address(MPL_CORE_PROGRAM_ID),
        args: {
          name: "Refund Test Collection",
          uri: "https://example.com/collection",
        }
      });

      await sendAndConfirm({ ix: createCollectionIx, payer: alice });

      // Create asset
      asset = await generateKeyPairSigner();
      const createAssetIx = getCreateCoreAssetInstruction({
        asset: asset,
        collection: collection.address,
        authority: undefined,
        payer: alice,
        owner: undefined,
        updateAuthority: undefined,
        systemProgram: SYSTEM_PROGRAM_ADDRESS,
        mplCoreProgram: address(MPL_CORE_PROGRAM_ID),
        args: {
          name: "Refund Test Asset",
          uri: "https://example.com/asset",
        }
      });

      await sendAndConfirm({ ix: createAssetIx, payer: alice });

      // Create an offer that we'll refund
      offerId = BigInt(Math.floor(Math.random() * 1_000_000_000_000));
      const requestedSolAmount = 1_000_000n;

      const ix = await getMakeOfferInstructionAsync({
        maker: alice,
        collection: address(collection.address),
        asset: address(asset.address),
        id: offerId,
        requestedSolAmount
      })

      await sendAndConfirm({ ix, payer: alice })

      // Store addresses
      escrowAccountAddress = ix.accounts[4]?.address;

      // Derive offer metadata PDA
      const [offerMetadata] = await getProgramDerivedAddress({
        programAddress: PROGRAM_ID,
        seeds: [
          new TextEncoder().encode("offer"),
          new Uint8Array(new BigUint64Array([offerId]).buffer),
        ],
      });
      offerMetadataAddress = offerMetadata;
    });

    it('should transfer the ownership back to maker if offer is still present', async () => {
      // Derive the escrow account address
      const [escrowAccount] = await getProgramDerivedAddress({
        programAddress: PROGRAM_ID,
        seeds: [
          new TextEncoder().encode("escrow"),
          new Uint8Array(new BigUint64Array([offerId]).buffer),
        ],
      });

      const ix = getRefundOfferInstruction({
        maker: alice,
        asset: address(asset.address),
        collection: address(collection.address),
        escrowAccount,
        offerMetadata: offerMetadataAddress,
        systemProgram: SYSTEM_PROGRAM_ADDRESS,
        mplCoreProgram: address(MPL_CORE_PROGRAM_ID),
      })

      const signature = await sendAndConfirm({ ix, payer: alice });

      expect(signature).toBeDefined();
      console.log('Refund offer signature:', signature);
      console.log('View Transaction on Solana Explorer');
      console.log(`https://explorer.solana.com/tx/${signature}?cluster=devnet`);
    });
  });
})

// Helper functions
let latestBlockhash: Awaited<ReturnType<typeof getLatestBlockhash>> | undefined
async function getLatestBlockhash(): Promise<Readonly<{ blockhash: Blockhash; lastValidBlockHeight: bigint }>> {
  if (latestBlockhash) {
    return latestBlockhash
  }
  return await rpc
    .getLatestBlockhash()
    .send()
    .then(({ value }) => value)
}
async function sendAndConfirm({ ix, payer }: { ix: Instruction; payer: KeyPairSigner }) {
  const tx = createTransaction({
    feePayer: payer,
    instructions: [ix],
    version: 'legacy',
    latestBlockhash: await getLatestBlockhash(),
  })
  const signedTransaction = await signTransactionMessageWithSigners(tx)
  return await sendAndConfirmTransaction(signedTransaction)
}

