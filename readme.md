# My Escrow Solana Program

This is my very first solana escrow program made with Anchor.
I deployed it on devnet and it kinda works I think 😅

## What it does

- Maker can put tokens in a vault
- Taker can take tokens from vault
- Maker can also cancel and take tokens back
- The vault is a PDA so its safe

## Instructions / How I used it

1. start() - this makes the vault PDA
2. deposit() - send tokens into the vault
3. withdraw() - get tokens back from vault

## Notes

- I didnt make any frontend yet, only the program is here
- You can run tests on playground or with anchor cli if u want
- I tried to add log msgs so you can see what happend
- The program id on devnet: 5zF8zmhxcTfsr5nZkDeea6Fr1ezyEfVfKCPF73FhzJFF

## Future things

- Maybe I will make a small dapp to call it from wallet
- Or add more tests lol
