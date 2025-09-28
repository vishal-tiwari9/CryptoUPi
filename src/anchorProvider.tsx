// src/anchorProvider.tsx
import React from "react";
import { Connection, PublicKey } from "@solana/web3.js";
import { AnchorProvider, Program, web3 } from "@project-serum/anchor";
import idl from "./idl.json"; // Anchor IDL after build
import { useWallet } from "@solana/wallet-adapter-react";

export const programId = new PublicKey("ReplaceWithYourProgramId");

export function useAnchorProgram() {
  const wallet = useWallet();
  const connection = new Connection("https://api.devnet.solana.com", "confirmed");
  const provider = new AnchorProvider(connection, wallet as any, AnchorProvider.defaultOptions());
  const program = new Program(idl as any, programId, provider);
  return { program, provider };
}
