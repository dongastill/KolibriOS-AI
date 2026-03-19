//! KolibriOS AI MemoryCell
//!
//! A living cell that manages simulated memory blocks.
//! Exposes gRPC APIs for allocation/deallocation and reports
//! usage metrics to the CND orchestrator.

mod memory_manager;
mod service;

use kolibrios_cells_common::proto::memory_cell_service_server::MemoryCellServiceServer;
use service::MemoryCellServiceImpl;
use std::net::SocketAddr;
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr: SocketAddr = "[::1]:50051".parse()?;
    let cell_service = MemoryCellServiceImpl::new("mem-001", 1024 * 1024); // 1MB simulated memory

    println!("MemoryCell [mem-001] starting on {addr}");
    println!("  Total memory: {} bytes", 1024 * 1024);

    Server::builder()
        .add_service(MemoryCellServiceServer::new(cell_service))
        .serve(addr)
        .await?;

    Ok(())
}
