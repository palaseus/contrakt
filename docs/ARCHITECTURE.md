# Contrakt Architecture

## Overview

Contrakt is a Language-Agnostic Smart Contract Playground that allows developers to write smart contracts in multiple languages and execute them in a unified WASM runtime.

## Core Components

### 1. Runtime (`/runtime`)

The runtime provides the core blockchain functionality:

- **WasmVM**: WASM virtual machine for executing contracts
- **Blockchain**: Main blockchain state and transaction processing
- **State**: Account management, storage, and event logging
- **Gas**: Deterministic gas metering system
- **Syscalls**: System call interface for contracts

#### Key Features:
- Deterministic execution (no floating-point operations)
- Gas metering for all operations
- Sandboxed execution environment
- Event logging system
- Storage management

### 2. Compiler (`/compiler`)

Language adapters that compile source code to WASM:

- **RustCompiler**: Uses cargo to compile Rust contracts
- **GoCompiler**: Uses TinyGo to compile Go contracts
- **CompilerAdapter**: Trait for implementing new language adapters

#### Adding New Languages:

To add support for a new language, implement the `CompilerAdapter` trait:

```rust
pub trait CompilerAdapter {
    fn compile(&self, source_path: &str) -> Result<CompilationResult>;
    fn language(&self) -> &str;
    fn is_valid_source(&self, source_path: &str) -> bool;
    fn get_dependencies(&self) -> Vec<String>;
}
```

### 3. CLI (`/cli`)

Command-line interface for interacting with the playground:

- `playground deploy --lang <language> <source>`: Deploy a contract
- `playground call <contract_id> <function> --args <json>`: Call a function
- `playground storage <contract_id> <key>`: Get storage value
- `playground events [contract_id]`: List events

### 4. SDK (`/sdk`)

Smart contract development library:

- **Storage**: Persistent storage operations
- **Events**: Event logging
- **Crypto**: Cryptographic operations

## Execution Flow

1. **Compilation**: Source code is compiled to WASM using language-specific adapters
2. **Deployment**: WASM bytecode is deployed to the blockchain
3. **Execution**: Functions are called through the WASM VM with gas metering
4. **State Management**: All state changes are tracked and persisted

## Security & Determinism

- All contracts execute in a sandboxed WASM environment
- Floating-point operations are disabled for determinism
- Gas metering prevents infinite loops
- System calls are limited to predefined functions
- No access to host system resources

## Gas Metering

Gas is consumed for:
- WASM instruction execution
- Storage operations (read/write)
- Cryptographic operations
- Event logging

## Storage Model

- Each contract has isolated storage
- Key-value storage with byte arrays
- Storage operations are gas-metered
- State is persisted in memory (can be extended to disk)

## Event System

- Contracts can emit events
- Events are logged with metadata
- Events can be filtered by contract
- Events include gas consumption data
