//! KolibriOS AI Microkernel
//!
//! The microkernel provides minimal core services:
//! - Inter-Process Communication (IPC)
//! - Task scheduling
//! - Memory management
//! - Hardware abstraction

mod ipc;
mod memory;
mod scheduler;

fn main() {
    println!("KolibriOS AI Microkernel v0.1.0");
    println!("Initializing core services...");

    ipc::init();
    scheduler::init();
    memory::init();

    println!("Microkernel initialized successfully.");
}
