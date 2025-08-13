use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let program_address = Pubkey::from_str("11111111111111111111111111111111")?;

    for i in 0u64..1_000_000 {
        let seed1 = b"helloWorld";
        let seed2 = i.to_le_bytes();
        let seeds: &[&[u8]] = &[seed1, &seed2];

        let (pda, bump) = Pubkey::find_program_address(seeds, &program_address);

        if bump < 240 {
            println!("");
            println!("seed: {:?}, {:?}", seed1, seed2);
            println!("PDA: {}", pda);
            println!("Bump: {}", bump);
            println!("");
        }
    }

    Ok(())
}
