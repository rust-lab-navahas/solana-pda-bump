import { Address, getProgramDerivedAddress } from "@solana/kit";

const programAddress = "11111111111111111111111111111111" as Address;

async function getData() {
    for(let i = 0; i < 1_000_000; i++) {
        const seeds = [`helloWorld`, `${i}`];
        const [pda, bump] = await getProgramDerivedAddress({
            programAddress,
            seeds
        });

        if (bump < 240) {
            console.log('')
            console.log(`seed: ${seeds[0]}`);
            console.log(`PDA: ${pda}`);
            console.log(`Bump: ${bump}`);
            console.log('')
        }

    }
}

getData();
