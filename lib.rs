use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

declare_id!("TU_PROGRAM_ID_AQUI"); // Ejecuta 'anchor keys list' para sacar la tuya

#[program]
pub mod alien_presale {
    use super::*;

    pub fn buy_tokens_with_spl(ctx: Context<BuyTokens>, amount_to_pay: u64) -> Result<()> {
        // Configuramos la transferencia del Token de pago (ej. USDC o USDT)
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_payment_ata.to_account_info(),
            to: ctx.accounts.vault_payment_ata.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        
        // Ejecutamos la transferencia (sustituyendo al SystemProgram de SOL)
        token::transfer(cpi_ctx, amount_to_pay)?;
        
        msg!("Tokens recibidos con éxito. ¡Venta procesada!");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct BuyTokens<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(mut)]
    pub user_payment_ata: Account<'info, TokenAccount>, // Cuenta del usuario
    
    #[account(mut)]
    pub vault_payment_ata: Account<'info, TokenAccount>, // Cuenta de la empresa
    
    pub token_program: Program<'info, Token>,
}
