//! Simulated Processor Manager
//!
//! Manages simulated CPU cores with task queuing and execution tracking.

use std::collections::{HashMap, VecDeque};

/// Task execution state.
#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum TaskState {
    Queued,
    Running,
    Completed,
    Failed,
}

/// Represents a task submitted to the processor.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub priority: u32,
    pub estimated_cycles: u64,
    pub cycles_used: u64,
    pub state: TaskState,
    pub assigned_core: Option<u32>,
}

/// Simulated CPU core.
#[derive(Debug)]
struct Core {
    id: u32,
    active: bool,
    current_task: Option<String>,
}

/// Manages simulated CPU cores and task scheduling.
pub struct ProcessorManager {
    cores: Vec<Core>,
    tasks: HashMap<String, Task>,
    task_queue: VecDeque<String>,
    completed_count: u32,
    failed_count: u32,
}

impl ProcessorManager {
    /// Create a new processor manager with the given number of cores.
    pub fn new(num_cores: u32) -> Self {
        let cores = (0..num_cores)
            .map(|id| Core {
                id,
                active: false,
                current_task: None,
            })
            .collect();

        ProcessorManager {
            cores,
            tasks: HashMap::new(),
            task_queue: VecDeque::new(),
            completed_count: 0,
            failed_count: 0,
        }
    }

    /// Submit a new task. Returns true if accepted.
    pub fn submit_task(
        &mut self,
        task_id: &str,
        task_name: &str,
        priority: u32,
        estimated_cycles: u64,
    ) -> bool {
        if self.tasks.contains_key(task_id) {
            return false;
        }

        let task = Task {
            id: task_id.to_string(),
            name: task_name.to_string(),
            priority,
            estimated_cycles,
            cycles_used: 0,
            state: TaskState::Queued,
            assigned_core: None,
        };

        self.tasks.insert(task_id.to_string(), task);
        self.task_queue.push_back(task_id.to_string());

        // Try to schedule immediately
        self.schedule_next();
        true
    }

    /// Try to schedule the next queued task on an available core.
    fn schedule_next(&mut self) {
        if let Some(free_core_id) = self.find_free_core() {
            if let Some(task_id) = self.task_queue.pop_front() {
                if let Some(task) = self.tasks.get_mut(&task_id) {
                    task.state = TaskState::Running;
                    task.assigned_core = Some(free_core_id);
                    // Simulate partial progress
                    task.cycles_used = task.estimated_cycles / 4;
                }
                self.cores[free_core_id as usize].active = true;
                self.cores[free_core_id as usize].current_task = Some(task_id);
            }
        }
    }

    /// Find a free core. Returns the core ID if available.
    fn find_free_core(&self) -> Option<u32> {
        self.cores.iter().find(|c| !c.active).map(|c| c.id)
    }

    /// Simulate completing a running task (for testing/demo purposes).
    #[allow(dead_code)]
    pub fn complete_task(&mut self, task_id: &str) -> bool {
        if let Some(task) = self.tasks.get_mut(task_id) {
            if task.state != TaskState::Running {
                return false;
            }
            task.state = TaskState::Completed;
            task.cycles_used = task.estimated_cycles;

            if let Some(core_id) = task.assigned_core {
                self.cores[core_id as usize].active = false;
                self.cores[core_id as usize].current_task = None;
            }
            self.completed_count += 1;

            // Schedule next queued task
            self.schedule_next();
            true
        } else {
            false
        }
    }

    /// Get task status.
    pub fn get_task(&self, task_id: &str) -> Option<&Task> {
        self.tasks.get(task_id)
    }

    /// Get metrics.
    pub fn total_cores(&self) -> u32 {
        self.cores.len() as u32
    }

    pub fn active_cores(&self) -> u32 {
        self.cores.iter().filter(|c| c.active).count() as u32
    }

    pub fn cpu_utilization(&self) -> f64 {
        if self.cores.is_empty() {
            return 0.0;
        }
        self.active_cores() as f64 / self.total_cores() as f64
    }

    pub fn queued_tasks(&self) -> u32 {
        self.task_queue.len() as u32
    }

    pub fn completed_tasks(&self) -> u32 {
        self.completed_count
    }

    pub fn failed_tasks(&self) -> u32 {
        self.failed_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_submit_task() {
        let mut mgr = ProcessorManager::new(2);
        assert!(mgr.submit_task("t1", "task-1", 1, 1000));
        let task = mgr.get_task("t1").unwrap();
        assert_eq!(task.state, TaskState::Running); // Should be scheduled immediately
        assert_eq!(mgr.active_cores(), 1);
    }

    #[test]
    fn test_submit_duplicate_task() {
        let mut mgr = ProcessorManager::new(2);
        assert!(mgr.submit_task("t1", "task-1", 1, 1000));
        assert!(!mgr.submit_task("t1", "task-1-dup", 1, 500));
    }

    #[test]
    fn test_task_queuing() {
        let mut mgr = ProcessorManager::new(1); // Only 1 core
        mgr.submit_task("t1", "task-1", 1, 1000);
        mgr.submit_task("t2", "task-2", 1, 1000);

        assert_eq!(mgr.active_cores(), 1);
        assert_eq!(mgr.queued_tasks(), 1); // t2 should be queued

        let task2 = mgr.get_task("t2").unwrap();
        assert_eq!(task2.state, TaskState::Queued);
    }

    #[test]
    fn test_complete_task() {
        let mut mgr = ProcessorManager::new(2);
        mgr.submit_task("t1", "task-1", 1, 1000);
        assert!(mgr.complete_task("t1"));
        assert_eq!(mgr.completed_tasks(), 1);
        assert_eq!(mgr.active_cores(), 0);
    }

    #[test]
    fn test_complete_schedules_next() {
        let mut mgr = ProcessorManager::new(1);
        mgr.submit_task("t1", "task-1", 1, 1000);
        mgr.submit_task("t2", "task-2", 1, 500);
        assert_eq!(mgr.queued_tasks(), 1);

        mgr.complete_task("t1");
        assert_eq!(mgr.queued_tasks(), 0);
        let task2 = mgr.get_task("t2").unwrap();
        assert_eq!(task2.state, TaskState::Running);
    }

    #[test]
    fn test_cpu_utilization() {
        let mut mgr = ProcessorManager::new(4);
        mgr.submit_task("t1", "task-1", 1, 1000);
        mgr.submit_task("t2", "task-2", 1, 1000);
        assert!((mgr.cpu_utilization() - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_metrics() {
        let mgr = ProcessorManager::new(4);
        assert_eq!(mgr.total_cores(), 4);
        assert_eq!(mgr.active_cores(), 0);
        assert_eq!(mgr.queued_tasks(), 0);
        assert_eq!(mgr.completed_tasks(), 0);
        assert_eq!(mgr.failed_tasks(), 0);
    }
}
