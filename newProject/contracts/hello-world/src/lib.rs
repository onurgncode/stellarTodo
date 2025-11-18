#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, log, symbol_short, Env, Symbol, String};

const TASK_COUNTER: Symbol = symbol_short!("TASK_CNT");

#[derive(Clone)]
#[contracttype]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub completed: bool,
}
#[contract]
pub struct TodoContract;

#[contractimpl]
impl TodoContract {
    /// Add a new task to the chain
    pub fn add_task(env: Env, description: String) -> u32 {
        // Get current task counter
        let mut task_id: u32 = env.storage().instance().get(&TASK_COUNTER).unwrap_or(0);
        task_id += 1;
        
        // Create new task
        let task = Task {
            id: task_id,
            description: description.clone(),
            completed: false,
        };
        
        // Store task counter
        env.storage().instance().set(&TASK_COUNTER, &task_id);
        
        // Store task with its ID as key
        let task_key = symbol_short!("TASK");
        env.storage().instance().set(&(task_key, task_id), &task);
        
        // Extend TTL
        env.storage().instance().extend_ttl(50, 100);
        
        log!(&env, "Task added: id={}, description={}", task_id, description);
        
        task_id
    }
    
    /// Complete a task by ID
    pub fn complete_task(env: Env, task_id: u32) -> bool {
        let task_key = symbol_short!("TASK");
        
        // Get task
        if let Some(mut task) = env.storage().instance().get::<(Symbol, u32), Task>(&(task_key.clone(), task_id)) {
            if task.completed {
                log!(&env, "Task {} already completed", task_id);
                return false;
            }
            
            // Mark as completed
            task.completed = true;
            env.storage().instance().set(&(task_key, task_id), &task);
            env.storage().instance().extend_ttl(50, 100);
            
            log!(&env, "Task {} completed", task_id);
            true
        } else {
            log!(&env, "Task {} not found", task_id);
            false
        }
    }
    
    /// Get task by ID
    pub fn get_task(env: Env, task_id: u32) -> Option<Task> {
        let task_key = symbol_short!("TASK");
        env.storage().instance().get::<(Symbol, u32), Task>(&(task_key, task_id))
    }
    
    /// Get total task count
    pub fn get_task_count(env: Env) -> u32 {
        env.storage().instance().get(&TASK_COUNTER).unwrap_or(0)
    }
}

mod test;