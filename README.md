# EquiPay: Decentralized Expense Sharing 💸

Welcome to **EquiPay**, a smart-contract powered solution built on the **Stellar blockchain** using the **Soroban SDK**. 

Managing shared expenses among friends, roommates, or travel companions often relies on centralized apps that require personal data and trust in a third-party server. EquiPay brings expense-splitting to Web3, giving users a transparent, trustless, and immutable ledger to track exactly who owes what.

## 🔗 Contract Details

- **Testnet Contract ID**: `CDMK3IP7FJYRSGAGO5B3Q6NZXALWFZCXSIFXWFUQY3JAWSXW7NKBLKJB`

![EquiPay Preview](screenshot.png)

## 🌟 Why EquiPay?

Traditional finance apps control your data and can alter records. EquiPay runs entirely on the blockchain:
- **No Middlemen**: Smart contracts govern the logic, not a corporate server.
- **True Ownership**: Your financial history is securely written on-chain.
- **Transparency**: Every added or settled expense is publicly verifiable on the Stellar network.

## 🛠 Features

EquiPay moves away from the typical Create-Read-Update-Delete (CRUD) mindset and introduces financial primitives for expense management:

1. **Register Expenses** (`add_expense`): Quickly add a shared expense by defining the total cost, the purpose, and how many heads are splitting it.
2. **List Active Tabs** (`list_expenses`): Fetch real-time data directly from the network instance storage.
3. **Settle Up** (`mark_settled`): Instead of deleting history, simply mark expenses as paid/settled to maintain financial tracking.
4. **Purge Records** (`remove_expense`): Remove an expense entry if it was created by mistake or is no longer needed.

## 💻 Technical Architecture

Unlike a basic note-taking tutorial, EquiPay implements:
- **Unique State Markers**: Boolean flags (`is_settled`) for advanced state management without destroying data.
- **Typed Returns**: Returns boolean checks and numerical IDs instead of arbitrary strings.
- **Robust Testing**: Included Rust native tests via Soroban's SDK to ensure mathematical consistency.

## 🚀 Future Roadmap

- **Wallet-to-Wallet Pay**: Enable automatic transfer of native XLM or USDC directly inside `mark_settled`.
- **Uneven Splits**: Upgrade the `heads` count to a custom breakdown mapping specific Stellar addresses to custom amounts.
- **Notifications**: Implement decentralized messaging to notify peers when a new expense is registered.

## 📦 Getting Started

### Prerequisites
- Install **Rust**
- Install the **Soroban CLI**
- Connect to a Stellar test network

### Usage

Compile and deploy your contract, then interact using the CLI:

```bash
# Add a $100 Dinner divided by 4 people
soroban contract invoke --id [CONTRACT_ID] -- source [YOUR_IDENTITY] -- add_expense --title "Dinner" --total_cost 100 --heads 4

# Check active expenses
soroban contract invoke --id [CONTRACT_ID] -- source [YOUR_IDENTITY] -- list_expenses

# Mark an expense as paid using its ID
soroban contract invoke --id [CONTRACT_ID] -- source [YOUR_IDENTITY] -- mark_settled --expense_id 123456789
```

---
*Built with ❤️ for Web3 Shared Economics.*
