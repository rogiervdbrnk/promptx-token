use anchor_lang::prelude::*;

declare_id!("FH3SsCcUzgB7pA3Sw9fmnfCjD6YrGNRujwSkkh7gijfC");

#[program]
pub mod promptx_solana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
