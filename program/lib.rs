// SOLBOARD — Anchor program for an on-chain bulletin board on Solana.
// Each tile is a PDA seeded by (x, y). Owners can claim, update, and transfer
// tiles. Claim fees go to the configured treasury account.
//
// Scaffold an Anchor workspace first:
//   anchor init solboard
//   # replace programs/solboard/src/lib.rs with this file
//   anchor build
//   anchor deploy --provider.cluster devnet   # test
//   anchor deploy --provider.cluster mainnet  # production

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};

declare_id!("11111111111111111111111111111111"); // <-- replace after `anchor build` prints your program ID

#[program]
pub mod solboard {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, price_lamports: u64) -> Result<()> {
        let board = &mut ctx.accounts.board;
        board.authority = ctx.accounts.authority.key();
        board.treasury = ctx.accounts.treasury.key();
        board.price_per_tile = price_lamports;
        board.total_claimed = 0;
        Ok(())
    }

    pub fn claim_tile(
        ctx: Context<ClaimTile>,
        x: u8,
        y: u8,
        title: String,
        link: String,
        color: String,
        image_url: String,
    ) -> Result<()> {
        require!(x < 50 && y < 50, BoardError::InvalidCoord);
        require!(title.len() <= 64,    BoardError::TitleTooLong);
        require!(link.len()  <= 200,   BoardError::LinkTooLong);
        require!(color.len() <= 8,     BoardError::ColorTooLong);
        require!(image_url.len() <= 256, BoardError::ImageUrlTooLong);

        // Pay the per-tile price into the treasury
        let price = ctx.accounts.board.price_per_tile;
        let ix = system_instruction::transfer(
            ctx.accounts.payer.key,
            ctx.accounts.treasury.key,
            price,
        );
        invoke(
            &ix,
            &[
                ctx.accounts.payer.to_account_info(),
                ctx.accounts.treasury.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        // Initialize the tile PDA
        let tile = &mut ctx.accounts.tile;
        tile.owner = ctx.accounts.payer.key();
        tile.x = x;
        tile.y = y;
        tile.title = title;
        tile.link = link;
        tile.color = color;
        tile.image_url = image_url;
        tile.claimed_at = Clock::get()?.unix_timestamp;

        let board = &mut ctx.accounts.board;
        board.total_claimed = board.total_claimed.saturating_add(1);

        Ok(())
    }

    pub fn update_tile(
        ctx: Context<UpdateTile>,
        title: String,
        link: String,
        color: String,
        image_url: String,
    ) -> Result<()> {
        require!(title.len() <= 64,      BoardError::TitleTooLong);
        require!(link.len()  <= 200,     BoardError::LinkTooLong);
        require!(color.len() <= 8,       BoardError::ColorTooLong);
        require!(image_url.len() <= 256, BoardError::ImageUrlTooLong);

        let tile = &mut ctx.accounts.tile;
        require_keys_eq!(tile.owner, ctx.accounts.owner.key(), BoardError::NotOwner);
        tile.title = title;
        tile.link = link;
        tile.color = color;
        tile.image_url = image_url;
        Ok(())
    }

    pub fn transfer_tile(ctx: Context<TransferTile>, new_owner: Pubkey) -> Result<()> {
        let tile = &mut ctx.accounts.tile;
        require_keys_eq!(tile.owner, ctx.accounts.owner.key(), BoardError::NotOwner);
        tile.owner = new_owner;
        Ok(())
    }

    // Authority can adjust the price (e.g., for sales or launches)
    pub fn set_price(ctx: Context<SetPrice>, new_price_lamports: u64) -> Result<()> {
        let board = &mut ctx.accounts.board;
        require_keys_eq!(board.authority, ctx.accounts.authority.key(), BoardError::NotAuthority);
        board.price_per_tile = new_price_lamports;
        Ok(())
    }
}

// =========================================================================
// ACCOUNTS
// =========================================================================

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + Board::SIZE,
        seeds = [b"board"],
        bump,
    )]
    pub board: Account<'info, Board>,
    /// CHECK: treasury is set at init time; any account works.
    pub treasury: AccountInfo<'info>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(x: u8, y: u8)]
pub struct ClaimTile<'info> {
    #[account(mut, seeds = [b"board"], bump)]
    pub board: Account<'info, Board>,
    #[account(
        init,
        payer = payer,
        space = 8 + Tile::SIZE,
        seeds = [b"tile", &[x], &[y]],
        bump,
    )]
    pub tile: Account<'info, Tile>,
    /// CHECK: must match board.treasury
    #[account(mut, address = board.treasury)]
    pub treasury: AccountInfo<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateTile<'info> {
    #[account(
        mut,
        seeds = [b"tile", &[tile.x], &[tile.y]],
        bump,
    )]
    pub tile: Account<'info, Tile>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct TransferTile<'info> {
    #[account(
        mut,
        seeds = [b"tile", &[tile.x], &[tile.y]],
        bump,
    )]
    pub tile: Account<'info, Tile>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct SetPrice<'info> {
    #[account(mut, seeds = [b"board"], bump)]
    pub board: Account<'info, Board>,
    pub authority: Signer<'info>,
}

// =========================================================================
// STATE
// =========================================================================

#[account]
pub struct Board {
    pub authority: Pubkey,       // 32
    pub treasury: Pubkey,        // 32
    pub price_per_tile: u64,     // 8
    pub total_claimed: u64,      // 8
}
impl Board { pub const SIZE: usize = 32 + 32 + 8 + 8; }

#[account]
pub struct Tile {
    pub owner: Pubkey,           // 32
    pub x: u8,                   // 1
    pub y: u8,                   // 1
    pub title: String,           // 4 + 64
    pub link: String,            // 4 + 200
    pub color: String,           // 4 + 8
    pub image_url: String,       // 4 + 256
    pub claimed_at: i64,         // 8
}
impl Tile {
    pub const SIZE: usize = 32 + 1 + 1 + (4 + 64) + (4 + 200) + (4 + 8) + (4 + 256) + 8;
}

// =========================================================================
// ERRORS
// =========================================================================

#[error_code]
pub enum BoardError {
    #[msg("Coordinate out of range (must be 0..50)")]
    InvalidCoord,
    #[msg("Title too long (max 64 chars)")]
    TitleTooLong,
    #[msg("Link too long (max 200 chars)")]
    LinkTooLong,
    #[msg("Color too long (max 8 chars, e.g. #RRGGBB)")]
    ColorTooLong,
    #[msg("Image URL too long (max 256 chars)")]
    ImageUrlTooLong,
    #[msg("Caller is not the tile owner")]
    NotOwner,
    #[msg("Caller is not the board authority")]
    NotAuthority,
}
