# Airline Bridge ✈️

**Airline Bridge** is a Soroban-based smart contract designed to facilitate cross-airline booking interactions on the Stellar network. It serves as a decentralized ledger for managing flight availability and securing bookings between different carrier ecosystems.

## Project Description
In the current aviation industry, booking across different airlines often requires complex private integrations. **Airline Bridge** leverages Stellar's Soroban smart contracts to create a transparent, immutable layer where airlines can list inventory and users can interact with multiple carriers through a single gateway. This bridge ensures that flight data and booking statuses are synchronized on-chain.

## What it does
- **Inventory Management:** Allows authorized airline entities to register flights with specific IDs, pricing, and seat capacities.
- **On-Chain Booking:** Enables users to sign transactions to reserve seats directly through the smart contract.
- **State Tracking:** Maintains a real-time record of "booked" vs. "available" seats to prevent overbooking within the bridge ecosystem.

## Features
* **Decentralized Listing:** No central server manages the flight list; it resides in the contract's instance storage.
* **Auth-Protected Bookings:** Uses Soroban's `Address.require_auth()` to ensure that bookings are only made by the legitimate account owner.
* **Scalable Storage:** Utilizes `Vec` storage patterns to handle multiple flight entries dynamically.
* **Interoperability Ready:** Designed to eventually integrate with Stellar Assets (XLM/USDC) for automated payments upon booking.

## Deployed Smart Contract Link
**Contract ID:** `XXX`  
*(Note: Replace this with your actual Contract ID after deploying to Testnet/Mainnet)*

---

## How to Build & Test

1.  **Build the contract:**
    ```bash
    stellar contract build
    ```

2.  **Run tests:**
    ```bash
    cargo test
    ```

3.  **Deploy to Testnet:**
    ```bash
    stellar contract deploy --network testnet --source alice --wasm target/wasm32-unknown-unknown/release/airline_bridge.wasm
    ```