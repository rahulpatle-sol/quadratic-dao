use anchor_lang::prelude::*;

use crate::Dao;

#[derive(Accounts)]
#[instruction(name: String)]
pub struct InitDao<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = Dao::DISCRIMINATOR.len() + Dao::INIT_SPACE,
        seeds = [b"dao", authority.key().as_ref()],
        bump,
    )]
    pub dao_account: Account<'info, Dao>,

    pub system_program: Program<'info, System>,
}

pub fn init_dao(ctx: Context<InitDao>, name: String) -> Result<()> {
    ctx.accounts.dao_account.set_inner(Dao {
        name,
        authority: ctx.accounts.authority.key(),
        proposal_count: 0,
        bump: ctx.bumps.dao_account,
    });

    Ok(())
}