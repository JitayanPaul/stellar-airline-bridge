# ✈️ Airline Bridge

**Airline Bridge** is a decentralized smart contract protocol built on **Soroban**, the native smart contract platform of the **Stellar** network. It serves as a unified middleware layer designed to bridge the gap between siloed airline booking systems, allowing for transparent seat management and cross-carrier interoperability.

---

## 📖 Project Description
In the traditional aviation industry, booking across different carriers often requires complex private integrations and slow settlement processes. **Airline Bridge** leverages the Stellar blockchain to create a "Single Source of Truth." It provides a decentralized ledger where airlines can list inventory and passengers can interact with multiple carriers through a single, secure gateway. 

By using Soroban’s programmable logic, the bridge ensures that bookings are atomic, immutable, and instantly verifiable without the need for traditional intermediaries.

## 🛠 What it does
* **Inventory Synchronization:** Allows authorized airline entities to register flights, set seat capacities, and define pricing on-chain.
* **Atomic Reservations:** Manages the real-time state of seat availability to prevent overbooking and ensure a seat is "locked" the moment a transaction is signed.
* **Secure Identity:** Links bookings directly to the user's Stellar public key, utilizing native blockchain authentication instead of vulnerable PNR (Passenger Name Record) codes.
* **Automated Logistics:** Provides a foundation for smart ticketing where flight data is stored in the contract's instance storage for easy access by third-party travel apps.

## ✨ Features
* **On-Chain Inventory:** No centralized database is required to check flight status; the data lives on the Stellar network.
* **Auth-Protected Bookings:** Uses Soroban’s `require_auth` to ensure only the account owner can spend credits or book seats in their name.
* **Real-Time State Tracking:** Automatically increments booking counts and checks against maximum capacity within the contract logic.
* **Efficient Gas Usage:** Optimized data structures (Soroban `Vec` and `Symbol`) to ensure low transaction costs for high-frequency booking.
* **Interoperability Ready:** Built to support future integrations with Stellar-native assets (USDC, XLM) for instant payment and settlement.

## 🔗 Deployed Smart Contract Link
**Contract ID:** `XXX`  
*(Replace this with your deployed address after running `stellar contract deploy`)*

---

## 🚀 Getting Started

### Prerequisites
* [Stellar CLI](https://developers.stellar.org/docs/smart-contracts/getting-started/setup) installed.
* Rust and the `wasm32-unknown-unknown` target.

### Build & Test
1.  **Build the contract:**
    ```bash
    stellar contract build
    ```

2.  **Run the test suite:**
    ```bash
    cargo test
    ```

3.  **Deploy to Testnet:**
    ```bash
    stellar contract deploy \
      --network testnet \
      --source <YOUR_ACCOUNT_ALIAS> \
      --wasm target/wasm32-unknown-unknown/release/airline_bridge.wasm
    ```

---

## 🗺 Future Roadmap
- [ ] **Dynamic Pricing:** Integration with Oracles to adjust prices based on demand.
- [ ] **Loyalty Bridge:** Swap "Frequent Flyer" points between airlines via the Stellar DEX.
- [ ] **NFT Boarding Passes:** Minting a unique NFT for every successful booking for easy airport verification.

---

**Airline Bridge** — *Moving the world, one block at a time.*
