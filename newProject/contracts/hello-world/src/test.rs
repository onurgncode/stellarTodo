#![cfg(test)]
use crate::{TodoContract, TodoContractClient, Task};
use soroban_sdk::{Env, String};

#[test]
fn test_add_task() {
    let env = Env::default();
    let contract_id = env.register(TodoContract, ());
    let client = TodoContractClient::new(&env, &contract_id);

    let description = String::from_str(&env, "Test task");
    let task_id = client.add_task(&description);
    
    assert_eq!(task_id, 1);
    assert_eq!(client.get_task_count(), 1);
}

#[test]
fn test_complete_task() {
    let env = Env::default();
    let contract_id = env.register(TodoContract, ());
    let client = TodoContractClient::new(&env, &contract_id);

    let description = String::from_str(&env, "Complete this task");
    let task_id = client.add_task(&description);
    
    // Task should not be completed initially
    let task = client.get_task(&task_id).unwrap();
    assert_eq!(task.completed, false);
    
    // Complete the task
    let result = client.complete_task(&task_id);
    assert_eq!(result, true);
    
    // Task should now be completed
    let task = client.get_task(&task_id).unwrap();
    assert_eq!(task.completed, true);
}

#[test]
fn test_multiple_tasks() {
    let env = Env::default();
    let contract_id = env.register(TodoContract, ());
    let client = TodoContractClient::new(&env, &contract_id);

    let task1_id = client.add_task(&String::from_str(&env, "Task 1"));
    let task2_id = client.add_task(&String::from_str(&env, "Task 2"));
    let task3_id = client.add_task(&String::from_str(&env, "Task 3"));
    
    assert_eq!(task1_id, 1);
    assert_eq!(task2_id, 2);
    assert_eq!(task3_id, 3);
    assert_eq!(client.get_task_count(), 3);
    
    // Complete task 2
    client.complete_task(&task2_id);
    
    let task1 = client.get_task(&task1_id).unwrap();
    let task2 = client.get_task(&task2_id).unwrap();
    let task3 = client.get_task(&task3_id).unwrap();
    
    assert_eq!(task1.completed, false);
    assert_eq!(task2.completed, true);
    assert_eq!(task3.completed, false);
}