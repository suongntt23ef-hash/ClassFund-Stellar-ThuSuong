# Soroban Project

## Contract Detail

- **Project name:** `vku-ec-project`
- **Contract name / Idea:** `ClassFund` (`QuyLopVKU` — ghi nhận quỹ lớp minh bạch trên chuỗi, chỉ lưu số liệu)
- **Network:** `Testnet`
- **Alias:** `my-contract`
- **Contract ID:** `CBQRXXFCTVPOUMIG6HPWVPPWC6TGZPY4DR6W7OMGR5JEYLW23J704FDY`
- **Account (`student`):** `GCI3FJ3DKVWOPFWB75T4NFL3X26LI3A6YLMVUUEAODOGNKFMR4D3ED4D`
- **Wasm Hash:** `41a349a03d47f9a989b9764d7f94dbabfc135ba246e33ef6ebac1c7a31c45f37`
- **Upload Tx:** `a3e68c5d63e003da07f3a2d31f562768474244715e7bc5c240e9a1d5a3863340`
- **Deploy Tx:** `9fe1e40bee53872af0fad1ac766610cb431f3f09ce358cd61929933a5fb14ae7`
- **Init Tx:** `e812655924c1a7937deedc8d209f43439cbeb1eebbfe31f5f08bddff9aeb3835`
- **Stellar Lab:** `https://lab.stellar.org/r/testnet/contract/CBQRXXFCTVPOUMIG6HPWVPPWC6TGZPY4DR6W7OMGR5JEYLW23J704FDY`[cite: 5, 6, 8]

## Project Structure

This repository uses the recommended structure for a Soroban project:

```text
.
├── contracts
│   └── hello_world
│       ├── src
│       │   ├── lib.rs
│       │   └── test.rs
│       └── Cargo.toml
├── Cargo.toml
├── AGENTS.md
└── README.md
```

- New Soroban contracts can be put in `contracts`, each in their own directory. There is already a `hello_world` contract in there to get you started.
- If you initialized this project with any other example contracts via `--with-example`, those contracts will be in the `contracts` directory as well.
- Contracts should have their own `Cargo.toml` files that rely on the top-level `Cargo.toml` workspace for their dependencies.
- Frontend libraries can be added to the top-level directory as well. If you initialized this project with a frontend template via `--frontend-template` you will have those files already included.
![ClassFund Contract](image.png)