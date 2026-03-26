#![cfg(test)]

use super::*;
use soroban_sdk::{Env, String};

#[test]
fn test_shared_expenses() {
    let env = Env::default();
    let contract_id = env.register_contract(None, SharedExpenseContract);
    let client = SharedExpenseContractClient::new(&env, &contract_id);

    assert_eq!(client.list_expenses().len(), 0);

    let title = String::from_str(&env, "Trip to Bali");
    let exp_id = client.add_expense(&title, &5000000, &5);
    
    let expenses = client.list_expenses();
    assert_eq!(expenses.len(), 1);
    
    let exp = expenses.get(0).unwrap();
    assert_eq!(exp.title, title);
    assert_eq!(exp.total_cost, 5000000);
    assert_eq!(exp.heads, 5);
    assert_eq!(exp.is_settled, false);

    // Mark as settled
    let settled = client.mark_settled(&exp_id);
    assert!(settled);

    let updated_exp = client.list_expenses().get(0).unwrap();
    assert_eq!(updated_exp.is_settled, true);

    // Remove
    let removed = client.remove_expense(&exp_id);
    assert!(removed);
    assert_eq!(client.list_expenses().len(), 0);
}
