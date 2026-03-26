#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug)]
pub struct ExpenseItem {
    pub expense_id: u64,
    pub title: String,
    pub total_cost: u64,
    pub heads: u32,
    pub is_settled: bool,
}

const EXPENSE_RECORDS: Symbol = symbol_short!("EXP_RECS");

#[contract]
pub struct SharedExpenseContract;

#[contractimpl]
impl SharedExpenseContract {
    /// Retrieve all active shared expenses
    pub fn list_expenses(env: Env) -> Vec<ExpenseItem> {
        env.storage().instance().get(&EXPENSE_RECORDS).unwrap_or(Vec::new(&env))
    }

    /// Add a new expense that needs to be shared. Returns the generated expense ID.
    pub fn add_expense(
        env: Env, 
        title: String, 
        total_cost: u64, 
        heads: u32
    ) -> u64 {
        let mut expenses: Vec<ExpenseItem> = env.storage().instance().get(&EXPENSE_RECORDS).unwrap_or(Vec::new(&env));
        let expense_id = env.prng().gen::<u64>();
        
        let new_expense = ExpenseItem {
            expense_id,
            title,
            total_cost,
            heads,
            is_settled: false,
        };
        
        expenses.push_back(new_expense);
        env.storage().instance().set(&EXPENSE_RECORDS, &expenses);
        
        expense_id
    }

    /// Update the status of a specific expense to indicate it has been paid/settled
    pub fn mark_settled(env: Env, expense_id: u64) -> bool {
        let mut expenses: Vec<ExpenseItem> = env.storage().instance().get(&EXPENSE_RECORDS).unwrap_or(Vec::new(&env));

        for i in 0..expenses.len() {
            if let Some(mut exp) = expenses.get(i) {
                if exp.expense_id == expense_id {
                    exp.is_settled = true;
                    expenses.set(i, exp); // Update the element in the vector
                    env.storage().instance().set(&EXPENSE_RECORDS, &expenses);
                    return true;
                }
            }
        }
        false
    }
    
    /// Completely remove an expense record from the blockchain
    pub fn remove_expense(env: Env, expense_id: u64) -> bool {
        let mut expenses: Vec<ExpenseItem> = env.storage().instance().get(&EXPENSE_RECORDS).unwrap_or(Vec::new(&env));

        for i in 0..expenses.len() {
            if let Some(exp) = expenses.get(i) {
                if exp.expense_id == expense_id {
                    expenses.remove(i);
                    env.storage().instance().set(&EXPENSE_RECORDS, &expenses);
                    return true;
                }
            }
        }
        false
    }
}

mod test;