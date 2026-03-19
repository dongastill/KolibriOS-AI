# Central Neural Device (CND) Orchestrator

The CND is the central orchestrator for KolibriOS AI's Living Cell Architecture.
It collects metrics from cells (MemoryCell, ProcessorCell) via gRPC and sends
commands to optimize system behavior.

## Setup

```bash
pip install -r requirements.txt
python -m grpc_tools.protoc -I../proto --python_out=./generated --grpc_python_out=./generated ../proto/cells.proto
python cnd_orchestrator.py
```

## Architecture

The CND acts as a simple agent that:
1. Periodically polls metrics from registered cells
2. Evaluates health and resource utilization
3. Sends commands when thresholds are exceeded (e.g., `allocate_more_memory`)
4. Logs all decisions for observability
