# Solana PDA Bump Check

Quick scripts in **TypeScript** and **Rust** to compare **Program Derived Address** bump values using the same seeds. 

Both scan seeds (`"helloWorld"` + counter) for the System Program and print cases where `bump < 240`.

For bumps to match, the seeds must be **identical at the byte level** —> watch
out for string vs. raw byte differences (e.g., UTF-8 vs. `to_le_bytes()`).
