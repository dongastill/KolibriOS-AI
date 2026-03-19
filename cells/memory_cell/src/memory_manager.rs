//! Simulated Memory Manager
//!
//! Manages a simulated memory block with allocation/deallocation support.
//! Tracks usage metrics for reporting to the CND orchestrator.

use std::collections::HashMap;

/// Represents an allocated memory block.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MemoryBlock {
    pub id: u64,
    pub offset: u64,
    pub size: u64,
    pub label: String,
}

/// Simulated memory manager with a fixed-size memory pool.
pub struct MemoryManager {
    total_bytes: u64,
    used_bytes: u64,
    next_block_id: u64,
    allocations: HashMap<u64, MemoryBlock>,
    next_offset: u64,
    allocation_count: u64,
    deallocation_count: u64,
}

impl MemoryManager {
    /// Create a new memory manager with the given total capacity.
    pub fn new(total_bytes: u64) -> Self {
        MemoryManager {
            total_bytes,
            used_bytes: 0,
            next_block_id: 1,
            allocations: HashMap::new(),
            next_offset: 0,
            allocation_count: 0,
            deallocation_count: 0,
        }
    }

    /// Allocate a memory block of the given size.
    pub fn allocate(&mut self, size: u64, label: &str) -> Result<MemoryBlock, String> {
        if size == 0 {
            return Err("Cannot allocate zero bytes".to_string());
        }
        if self.used_bytes + size > self.total_bytes {
            return Err(format!(
                "Insufficient memory: requested {size} bytes, available {} bytes",
                self.total_bytes - self.used_bytes
            ));
        }

        let block = MemoryBlock {
            id: self.next_block_id,
            offset: self.next_offset,
            size,
            label: label.to_string(),
        };

        self.next_block_id += 1;
        self.next_offset += size;
        self.used_bytes += size;
        self.allocation_count += 1;
        self.allocations.insert(block.id, block.clone());

        Ok(block)
    }

    /// Deallocate a memory block by its ID.
    pub fn deallocate(&mut self, block_id: u64) -> Result<u64, String> {
        match self.allocations.remove(&block_id) {
            Some(block) => {
                self.used_bytes -= block.size;
                self.deallocation_count += 1;
                Ok(block.size)
            }
            None => Err(format!("Block {block_id} not found")),
        }
    }

    /// Get current memory usage metrics.
    pub fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    pub fn used_bytes(&self) -> u64 {
        self.used_bytes
    }

    pub fn free_bytes(&self) -> u64 {
        self.total_bytes - self.used_bytes
    }

    pub fn allocation_count(&self) -> u32 {
        self.allocations.len() as u32
    }

    /// Calculate fragmentation ratio (simplified: ratio of gaps to total).
    pub fn fragmentation_ratio(&self) -> f64 {
        if self.allocation_count == 0 || self.deallocation_count == 0 {
            return 0.0;
        }
        // Simplified fragmentation metric: deallocs / total ops
        let total_ops = self.allocation_count + self.deallocation_count;
        self.deallocation_count as f64 / total_ops as f64
    }

    /// Get the utilization ratio (0.0 - 1.0).
    pub fn utilization(&self) -> f64 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        self.used_bytes as f64 / self.total_bytes as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allocate_success() {
        let mut mgr = MemoryManager::new(1024);
        let block = mgr.allocate(256, "test").unwrap();
        assert_eq!(block.id, 1);
        assert_eq!(block.size, 256);
        assert_eq!(mgr.used_bytes(), 256);
        assert_eq!(mgr.free_bytes(), 768);
    }

    #[test]
    fn test_allocate_insufficient_memory() {
        let mut mgr = MemoryManager::new(256);
        let result = mgr.allocate(512, "too-big");
        assert!(result.is_err());
    }

    #[test]
    fn test_allocate_zero_bytes() {
        let mut mgr = MemoryManager::new(1024);
        let result = mgr.allocate(0, "zero");
        assert!(result.is_err());
    }

    #[test]
    fn test_deallocate_success() {
        let mut mgr = MemoryManager::new(1024);
        let block = mgr.allocate(256, "test").unwrap();
        let freed = mgr.deallocate(block.id).unwrap();
        assert_eq!(freed, 256);
        assert_eq!(mgr.used_bytes(), 0);
        assert_eq!(mgr.free_bytes(), 1024);
    }

    #[test]
    fn test_deallocate_not_found() {
        let mut mgr = MemoryManager::new(1024);
        let result = mgr.deallocate(999);
        assert!(result.is_err());
    }

    #[test]
    fn test_multiple_allocations() {
        let mut mgr = MemoryManager::new(1024);
        let b1 = mgr.allocate(100, "a").unwrap();
        let b2 = mgr.allocate(200, "b").unwrap();
        let _b3 = mgr.allocate(300, "c").unwrap();
        assert_eq!(mgr.used_bytes(), 600);
        assert_eq!(mgr.allocation_count(), 3);

        mgr.deallocate(b1.id).unwrap();
        mgr.deallocate(b2.id).unwrap();
        assert_eq!(mgr.used_bytes(), 300);
        assert_eq!(mgr.allocation_count(), 1);
    }

    #[test]
    fn test_utilization() {
        let mut mgr = MemoryManager::new(1000);
        mgr.allocate(500, "half").unwrap();
        assert!((mgr.utilization() - 0.5).abs() < f64::EPSILON);
    }
}
