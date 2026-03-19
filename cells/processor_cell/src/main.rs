//! KolibriOS AI ProcessorCell
//!
//! A living cell that simulates CPU core management.
//! Exposes gRPC APIs for task execution and reports
//! CPU usage metrics to the CND orchestrator.

mod processor_manager;
mod service;

use kolibrios_cells_common::proto::processor_cell_service_server::ProcessorCellServiceServer;
use service::ProcessorCellServiceImpl;
use std::net::SocketAddr;
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr: SocketAddr = "[::1]:50052".parse()?;
    let cell_service = ProcessorCellServiceImpl::new("proc-001", 4); // 4 simulated cores

    println!("ProcessorCell [proc-001] starting on {addr}");
    println!("  Simulated cores: 4");

    Server::builder()
        .add_service(ProcessorCellServiceServer::new(cell_service))
        .serve(addr)
        .await?;

    Ok(())
}
