
use anchor_lang::prelude::*;

declare_id!("Count3AcZucFDPSFBAeHkQ6AvttieKUkyJ8HiQGhQwe"); // update after deploy

#[program]
pub mod defi_upi {
    use super::*;

    pub fn register_user(ctx: Context<RegisterUser>, username_hash: [u8; 32], phone_hash: [u8; 32]) -> Result<()> {
        let acct = &mut ctx.accounts.user_reg;
        acct.owner = *ctx.accounts.owner.key;
        acct.username_hash = username_hash;
        acct.phone_hash = phone_hash;
        acct.bump = *ctx.bumps.get("user_reg").unwrap();
        Ok(())
    }

    pub fn transfer_to_username(ctx: Context<TransferToUsername>, amount: u64) -> Result<()> {
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.from.key(),
            &ctx.accounts.to.key(),
            amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.from.to_account_info(),
                ctx.accounts.to.to_account_info(),
            ],
        )?;
        Ok(())
    }

    pub fn create_request(ctx: Context<CreateRequest>, amount: u64, memo: String) -> Result<()> {
        let req = &mut ctx.accounts.request;
        req.requester = *ctx.accounts.requester.key;
        req.recipient = ctx.accounts.recipient.key();
        req.amount = amount;
        req.memo = memo;
        req.bump = *ctx.bumps.get("request").unwrap();
        Ok(())
    }

    pub fn accept_request(ctx: Context<AcceptRequest>) -> Result<()> {
        // transfer SOL from acceptor (payer) to recipient
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.payer.key(),
            &ctx.accounts.request.recipient,
            ctx.accounts.request.amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.payer.to_account_info(),
                ctx.accounts.recipient.to_account_info(),
            ],
        )?;
        // optionally close request account
        Ok(())
    }
}

#[account]
pub struct UserReg {
    pub owner: Pubkey,
    pub username_hash: [u8; 32],
    pub phone_hash: [u8; 32],
    pub bump: u8,
}

#[account]
pub struct Request {
    pub requester: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub memo: String,
    pub bump: u8,
}

// Contexts
#[derive(Accounts)]
#[instruction(username_hash: [u8;32], phone_hash: [u8;32])]
pub struct RegisterUser<'info> {
    #[account(
        init_if_needed,
        payer = owner,
        space = 8 + 32 + 32 + 32 + 1,
        seeds = [b"user", username_hash.as_ref()],
        bump
    )]
    pub user_reg: Account<'info, UserReg>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct TransferToUsername<'info> {
    #[account(mut)]
    pub from: Signer<'info>,

    /// CHECK: resolved recipient account
    #[account(mut)]
    pub to: UncheckedAccount<'info>,
}

#[derive(Accounts)]
#[instruction(amount: u64)]
pub struct CreateRequest<'info> {
    #[account(
        init,
        payer = requester,
        space = 8 + 32 + 32 + 8 + 4 + 200 + 1, // adjust memo max len
        seeds = [b"req", requester.key().as_ref(), &Clock::get()?.unix_timestamp.to_le_bytes()],
        bump
    )]
    pub request: Account<'info, Request>,

    #[account(mut)]
    pub requester: Signer<'info>,

    /// CHECK: recipient pubkey
    pub recipient: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AcceptRequest<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,

    #[account(mut)]
    pub request: Account<'info, Request>,
}
