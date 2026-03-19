"""
KolibriOS AI - Central Neural Device (CND) Orchestrator

The CND is the central intelligence of the Living Cell Architecture.
It collects metrics from cells, evaluates system health, and sends
commands to optimize resource usage and prevent failures.
"""

import logging
import time
from dataclasses import dataclass, field
from enum import Enum
from typing import Optional

from prometheus_client import CollectorRegistry, Gauge, start_http_server

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [CND] %(levelname)s %(message)s",
)
logger = logging.getLogger("cnd")


# ============================================================================
# Data Models
# ============================================================================


class CellHealthStatus(Enum):
    HEALTHY = 0
    DEGRADED = 1
    CRITICAL = 2
    RECOVERING = 3


class CommandType(Enum):
    ALLOCATE_MEMORY = 0
    DEALLOCATE_MEMORY = 1
    EXECUTE_TASK = 2
    ADJUST_PRIORITY = 3
    HEALTH_CHECK = 4
    SHUTDOWN = 5


@dataclass
class CellMetrics:
    """Metrics reported by a cell."""

    cell_id: str
    cell_type: str
    health: CellHealthStatus
    timestamp_ms: int
    metrics: dict = field(default_factory=dict)


@dataclass
class CellCommand:
    """Command to send to a cell."""

    command_id: str
    target_cell_id: str
    command_type: CommandType
    parameters: dict = field(default_factory=dict)


@dataclass
class CommandResponse:
    """Response from a cell after executing a command."""

    command_id: str
    success: bool
    message: str
    result_data: dict = field(default_factory=dict)


# ============================================================================
# CND Orchestrator
# ============================================================================


class CndOrchestrator:
    """
    Central Neural Device - the brain of KolibriOS AI.

    Responsibilities:
    - Collect and aggregate metrics from all registered cells
    - Evaluate system health based on metrics thresholds
    - Generate and dispatch commands to optimize the system
    - Track command history and outcomes for learning
    """

    # Thresholds for decision making
    MEMORY_HIGH_THRESHOLD = 0.80
    MEMORY_CRITICAL_THRESHOLD = 0.95
    CPU_HIGH_THRESHOLD = 0.80
    CPU_CRITICAL_THRESHOLD = 0.95

    def __init__(self, cnd_id: str = "cnd-001", registry: Optional[CollectorRegistry] = None):
        self.cnd_id = cnd_id
        self.registered_cells: dict[str, CellMetrics] = {}
        self.command_history: list[tuple[CellCommand, Optional[CommandResponse]]] = []
        self._next_command_id = 1

        # Prometheus metrics for CND itself
        self._registry = registry or CollectorRegistry()
        self._cells_registered = Gauge(
            "cnd_cells_registered", "Number of registered cells",
            registry=self._registry,
        )
        self._commands_issued = Gauge(
            "cnd_commands_issued_total", "Total commands issued",
            registry=self._registry,
        )
        self._system_health = Gauge(
            "cnd_system_health", "Overall system health (0=healthy, 1=degraded, 2=critical)",
            registry=self._registry,
        )

        logger.info("CND Orchestrator [%s] initialized", self.cnd_id)

    def _generate_command_id(self) -> str:
        cmd_id = f"cmd-{self._next_command_id:06d}"
        self._next_command_id += 1
        return cmd_id

    # ========================================================================
    # Metrics Collection
    # ========================================================================

    def receive_metrics(self, metrics: CellMetrics) -> None:
        """Receive and store metrics from a cell."""
        self.registered_cells[metrics.cell_id] = metrics
        self._cells_registered.set(len(self.registered_cells))
        logger.info(
            "Received metrics from %s [%s]: health=%s",
            metrics.cell_id,
            metrics.cell_type,
            metrics.health.name,
        )

    # ========================================================================
    # Decision Engine
    # ========================================================================

    def evaluate_and_act(self) -> list[CellCommand]:
        """
        Evaluate all cell metrics and generate commands as needed.
        Returns a list of commands that should be dispatched.
        """
        commands: list[CellCommand] = []

        for cell_id, metrics in self.registered_cells.items():
            cell_commands = self._evaluate_cell(cell_id, metrics)
            commands.extend(cell_commands)

        # Update overall system health
        self._update_system_health()

        if commands:
            logger.info("Generated %d commands from evaluation", len(commands))
        else:
            logger.debug("No commands generated - system nominal")

        return commands

    def _evaluate_cell(self, cell_id: str, metrics: CellMetrics) -> list[CellCommand]:
        """Evaluate a single cell's metrics and generate commands."""
        commands: list[CellCommand] = []

        if metrics.cell_type == "memory":
            commands.extend(self._evaluate_memory_cell(cell_id, metrics))
        elif metrics.cell_type == "processor":
            commands.extend(self._evaluate_processor_cell(cell_id, metrics))

        return commands

    def _evaluate_memory_cell(
        self, cell_id: str, metrics: CellMetrics
    ) -> list[CellCommand]:
        """Evaluate MemoryCell metrics and generate commands."""
        commands: list[CellCommand] = []
        utilization = metrics.metrics.get("utilization", 0.0)

        if utilization > self.MEMORY_CRITICAL_THRESHOLD:
            logger.warning(
                "CRITICAL: %s memory utilization at %.1f%%",
                cell_id,
                utilization * 100,
            )
            commands.append(
                CellCommand(
                    command_id=self._generate_command_id(),
                    target_cell_id=cell_id,
                    command_type=CommandType.DEALLOCATE_MEMORY,
                    parameters={"reason": "critical_utilization", "target_free_percent": "20"},
                )
            )
        elif utilization > self.MEMORY_HIGH_THRESHOLD:
            logger.warning(
                "WARNING: %s memory utilization at %.1f%%",
                cell_id,
                utilization * 100,
            )
            commands.append(
                CellCommand(
                    command_id=self._generate_command_id(),
                    target_cell_id=cell_id,
                    command_type=CommandType.HEALTH_CHECK,
                    parameters={"reason": "high_utilization"},
                )
            )

        # Check health status
        if metrics.health == CellHealthStatus.CRITICAL:
            commands.append(
                CellCommand(
                    command_id=self._generate_command_id(),
                    target_cell_id=cell_id,
                    command_type=CommandType.HEALTH_CHECK,
                    parameters={"reason": "critical_health"},
                )
            )

        return commands

    def _evaluate_processor_cell(
        self, cell_id: str, metrics: CellMetrics
    ) -> list[CellCommand]:
        """Evaluate ProcessorCell metrics and generate commands."""
        commands: list[CellCommand] = []
        cpu_util = metrics.metrics.get("cpu_utilization", 0.0)
        queued = metrics.metrics.get("queued_tasks", 0)

        if cpu_util > self.CPU_CRITICAL_THRESHOLD:
            logger.warning(
                "CRITICAL: %s CPU utilization at %.1f%%",
                cell_id,
                cpu_util * 100,
            )
            commands.append(
                CellCommand(
                    command_id=self._generate_command_id(),
                    target_cell_id=cell_id,
                    command_type=CommandType.ADJUST_PRIORITY,
                    parameters={"action": "reduce_load", "reason": "critical_cpu"},
                )
            )
        elif cpu_util > self.CPU_HIGH_THRESHOLD and queued > 0:
            logger.info(
                "High CPU on %s with %d queued tasks - adjusting priorities",
                cell_id,
                int(queued),
            )
            commands.append(
                CellCommand(
                    command_id=self._generate_command_id(),
                    target_cell_id=cell_id,
                    command_type=CommandType.ADJUST_PRIORITY,
                    parameters={"action": "rebalance", "reason": "high_cpu_with_queue"},
                )
            )

        return commands

    def _update_system_health(self) -> None:
        """Update overall system health based on all cells."""
        if not self.registered_cells:
            self._system_health.set(0)
            return

        worst_health = CellHealthStatus.HEALTHY
        for metrics in self.registered_cells.values():
            if metrics.health.value > worst_health.value:
                worst_health = metrics.health

        self._system_health.set(worst_health.value)

    # ========================================================================
    # Command Dispatch
    # ========================================================================

    def dispatch_command(self, command: CellCommand) -> CommandResponse:
        """
        Dispatch a command to a target cell.
        In a full implementation, this would use gRPC to send the command.
        For now, it simulates the dispatch and logs the action.
        """
        logger.info(
            "Dispatching %s to %s: %s",
            command.command_type.name,
            command.target_cell_id,
            command.parameters,
        )

        self._commands_issued.inc()

        # Simulated response (in production, this would be a gRPC call)
        response = CommandResponse(
            command_id=command.command_id,
            success=True,
            message=f"Command {command.command_type.name} acknowledged by {command.target_cell_id}",
        )

        self.command_history.append((command, response))
        return response

    # ========================================================================
    # Status
    # ========================================================================

    def get_system_status(self) -> dict:
        """Get a summary of the current system status."""
        return {
            "cnd_id": self.cnd_id,
            "registered_cells": len(self.registered_cells),
            "total_commands_issued": len(self.command_history),
            "cells": {
                cell_id: {
                    "type": m.cell_type,
                    "health": m.health.name,
                    "metrics": m.metrics,
                }
                for cell_id, m in self.registered_cells.items()
            },
        }


# ============================================================================
# Main Entry Point
# ============================================================================


def main() -> None:
    """Run the CND orchestrator with simulated cell metrics."""
    # Start Prometheus metrics server
    start_http_server(9090)
    logger.info("Prometheus metrics server started on :9090")

    cnd = CndOrchestrator("cnd-001")

    # Simulate receiving metrics from cells
    memory_metrics = CellMetrics(
        cell_id="mem-001",
        cell_type="memory",
        health=CellHealthStatus.HEALTHY,
        timestamp_ms=int(time.time() * 1000),
        metrics={
            "total_bytes": 1048576,
            "used_bytes": 524288,
            "free_bytes": 524288,
            "utilization": 0.5,
            "allocation_count": 10,
            "fragmentation_ratio": 0.1,
        },
    )

    processor_metrics = CellMetrics(
        cell_id="proc-001",
        cell_type="processor",
        health=CellHealthStatus.HEALTHY,
        timestamp_ms=int(time.time() * 1000),
        metrics={
            "total_cores": 4,
            "active_cores": 2,
            "cpu_utilization": 0.5,
            "queued_tasks": 3,
            "completed_tasks": 15,
            "failed_tasks": 0,
        },
    )

    # Register metrics
    cnd.receive_metrics(memory_metrics)
    cnd.receive_metrics(processor_metrics)

    # Evaluate and act
    commands = cnd.evaluate_and_act()
    for cmd in commands:
        cnd.dispatch_command(cmd)

    # Print system status
    status = cnd.get_system_status()
    logger.info("System status: %s", status)

    # Simulate high memory usage scenario
    logger.info("--- Simulating high memory usage ---")
    high_mem_metrics = CellMetrics(
        cell_id="mem-001",
        cell_type="memory",
        health=CellHealthStatus.Degraded,
        timestamp_ms=int(time.time() * 1000),
        metrics={
            "total_bytes": 1048576,
            "used_bytes": 943718,
            "free_bytes": 104858,
            "utilization": 0.90,
            "allocation_count": 50,
            "fragmentation_ratio": 0.35,
        },
    )
    cnd.receive_metrics(high_mem_metrics)
    commands = cnd.evaluate_and_act()
    for cmd in commands:
        response = cnd.dispatch_command(cmd)
        logger.info("Response: %s", response)

    logger.info("CND orchestrator demo complete")


if __name__ == "__main__":
    main()
