use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount, Transfer};

declare_id!("5zF8zmhxcTfsr5nZkDeea6Fr1ezyEfVfKCPF73FhzJFF");

#[program]
pub mod token_vault_beginner {
    use super::*;

    pub fn start(ctx: Context<StartVault>) -> Result<()> {
        msg!("Vault initialized! Nothing else yet.");
        Ok(())
    }

    pub fn deposit(ctx: Context<TokenTransfer>, amount: u64) -> Result<()> {
        msg!("Depositing {} tokens!", amount);

        anchor_spl::token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.user_token_account.to_account_info(),
                    to: ctx.accounts.vault_account.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            amount,
        )?;

        Ok(())
    }

    pub fn withdraw(ctx: Context<TokenTransfer>, amount: u64) -> Result<()> {
        msg!("Withdrawing {} tokens!", amount);

        let bump = ctx.bumps.vault_owner;
        anchor_spl::token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault_account.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: ctx.accounts.vault_owner.to_account_info(),
                },
                &[&[b"vault_owner".as_ref(), &[bump]][..]],
            ),
            amount,
        )?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct StartVault<'info> {
    #[account(
        init_if_needed,
        payer = user,
        seeds=[b"vault_owner"],
        bump,
        space = 8
    )]
    vault_owner: AccountInfo<'info>,

    #[account(
        init_if_needed,
        payer = user,
        seeds=[b"vault", mint.key().as_ref()],
        token::mint = mint,
        token::authority = vault_owner,
        bump
    )]
    vault_account: Account<'info, TokenAccount>,

    mint: Account<'info, Mint>,

    #[account(mut)]
    user: Signer<'info>,

    token_program: Program<'info, Token>,
    system_program: Program<'info, System>,
    rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct TokenTransfer<'info> {
    #[account(
        mut,
        seeds=[b"vault_owner"],
        bump
    )]
    vault_owner: AccountInfo<'info>,

    #[account(
        mut,
        seeds=[b"vault", mint.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = vault_owner
    )]
    vault_account: Account<'info, TokenAccount>,

    #[account(mut)]
    user_token_account: Account<'info, TokenAccount>,

    mint: Account<'info, Mint>,

    #[account(mut)]
    user: Signer<'info>,

    token_program: Program<'info, Token>,
    system_program: Program<'info, System>,
    rent: Sysvar<'info, Rent>,
}
