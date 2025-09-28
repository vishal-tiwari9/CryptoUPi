// src/register.tsx (simplified)
import React, { useState } from "react";
import { useAnchorProgram } from "./anchorProvider";
import { hashToBytes32, userPDA } from "./utils/sol";
import { PublicKey } from "@solana/web3.js";

export default function Register() {
  const { program, provider } = useAnchorProgram();
  const [username, setUsername] = useState("");
  const [phone, setPhone] = useState("");

  const register = async () => {
    if (!provider.publicKey) return alert("Connect wallet");
    const usernameHash = hashToBytes32(username.toLowerCase());
    const phoneHash = hashToBytes32(phone);

    const [userPda, bump] = await PublicKey.findProgramAddress(
      [Buffer.from("user"), Buffer.from(usernameHash)],
      program.programId
    );

    await program.rpc.registerUser(Array.from(usernameHash), Array.from(phoneHash), {
      accounts: {
        userReg: userPda,
        owner: provider.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      },
      signers: [],
    });

    console.log("registered:", userPda.toBase58());
  };

  return (
    <div>
      <input value={username} onChange={(e) => setUsername(e.target.value)} placeholder="@username" />
      <input value={phone} onChange={(e) => setPhone(e.target.value)} placeholder="+919xxxxxxxx" />
      <button onClick={register}>Register</button>
    </div>
  );
}
