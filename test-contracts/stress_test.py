#!/usr/bin/env python3
"""
Contrakt Stress Testing Suite
This script performs comprehensive stress testing of the Contrakt platform
"""

import subprocess
import time
import threading
import json
import os
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed
from typing import List, Dict, Any
import statistics

class StressTestSuite:
    def __init__(self):
        self.results = []
        self.performance_metrics = {}
        self.error_count = 0
        self.success_count = 0
        
    def run_command(self, command: str, timeout: int = 30) -> tuple:
        """Run a command and return (success, output, error, duration)"""
        start_time = time.time()
        try:
            result = subprocess.run(
                command.split(),
                capture_output=True,
                text=True,
                timeout=timeout
            )
            duration = time.time() - start_time
            return result.returncode == 0, result.stdout, result.stderr, duration
        except subprocess.TimeoutExpired:
            duration = time.time() - start_time
            return False, "", "Command timed out", duration
        except Exception as e:
            duration = time.time() - start_time
            return False, "", str(e), duration
    
    def test_concurrent_deployments(self, num_contracts: int = 10):
        """Test concurrent contract deployments"""
        print(f"🚀 Testing concurrent deployment of {num_contracts} contracts")
        
        def deploy_contract(contract_id: int):
            command = f"cargo run --bin playground -- deploy --lang rust test-contracts/rust_counter.rs"
            success, output, error, duration = self.run_command(command, 60)
            return {
                "contract_id": contract_id,
                "success": success,
                "duration": duration,
                "error": error
            }
        
        start_time = time.time()
        with ThreadPoolExecutor(max_workers=5) as executor:
            futures = [executor.submit(deploy_contract, i) for i in range(num_contracts)]
            results = [future.result() for future in as_completed(futures)]
        
        total_time = time.time() - start_time
        successful = len([r for r in results if r["success"]])
        
        print(f"   ✅ Successful deployments: {successful}/{num_contracts}")
        print(f"   ⏱️ Total time: {total_time:.2f}s")
        print(f"   📊 Average time per deployment: {total_time/num_contracts:.2f}s")
        
        self.performance_metrics["concurrent_deployments"] = {
            "total_contracts": num_contracts,
            "successful": successful,
            "total_time": total_time,
            "average_time": total_time/num_contracts
        }
        
        return results
    
    def test_rapid_cli_calls(self, num_calls: int = 100):
        """Test rapid CLI calls"""
        print(f"⚡ Testing rapid CLI calls ({num_calls} calls)")
        
        def make_cli_call(call_id: int):
            commands = [
                "cargo run --bin playground -- account 0x123",
                "cargo run --bin playground -- events",
                "cargo run --bin playground -- storage 0x456 balance",
                "cargo run --bin playground -- call 0x789 get_count"
            ]
            command = commands[call_id % len(commands)]
            success, output, error, duration = self.run_command(command, 30)
            return {
                "call_id": call_id,
                "success": success,
                "duration": duration,
                "error": error
            }
        
        start_time = time.time()
        with ThreadPoolExecutor(max_workers=10) as executor:
            futures = [executor.submit(make_cli_call, i) for i in range(num_calls)]
            results = [future.result() for future in as_completed(futures)]
        
        total_time = time.time() - start_time
        successful = len([r for r in results if r["success"]])
        durations = [r["duration"] for r in results if r["success"]]
        
        print(f"   ✅ Successful calls: {successful}/{num_calls}")
        print(f"   ⏱️ Total time: {total_time:.2f}s")
        print(f"   📊 Average response time: {statistics.mean(durations):.3f}s")
        print(f"   📊 Median response time: {statistics.median(durations):.3f}s")
        
        self.performance_metrics["rapid_cli_calls"] = {
            "total_calls": num_calls,
            "successful": successful,
            "total_time": total_time,
            "average_response_time": statistics.mean(durations),
            "median_response_time": statistics.median(durations)
        }
        
        return results
    
    def test_memory_usage(self):
        """Test memory usage during operations"""
        print("🧠 Testing memory usage")
        
        def get_memory_usage():
            try:
                result = subprocess.run(
                    ["ps", "-o", "pid,rss,vsz", "-p", str(os.getpid())],
                    capture_output=True,
                    text=True
                )
                lines = result.stdout.strip().split('\n')
                if len(lines) > 1:
                    parts = lines[1].split()
                    return int(parts[1]) if len(parts) > 1 else 0
                return 0
            except:
                return 0
        
        initial_memory = get_memory_usage()
        
        # Run memory-intensive operations
        operations = [
            "cargo build --quiet",
            "cargo run --bin playground -- --help",
            "cargo run --bin playground -- events",
            "cargo run --bin playground -- account 0x123"
        ]
        
        memory_usage = []
        for operation in operations:
            self.run_command(operation, 60)
            memory_usage.append(get_memory_usage())
        
        max_memory = max(memory_usage) if memory_usage else 0
        memory_increase = max_memory - initial_memory
        
        print(f"   📊 Initial memory: {initial_memory} KB")
        print(f"   📊 Peak memory: {max_memory} KB")
        print(f"   📊 Memory increase: {memory_increase} KB")
        
        self.performance_metrics["memory_usage"] = {
            "initial_memory": initial_memory,
            "peak_memory": max_memory,
            "memory_increase": memory_increase
        }
    
    def test_compilation_performance(self):
        """Test compilation performance"""
        print("🔨 Testing compilation performance")
        
        # Clean build
        self.run_command("cargo clean", 30)
        
        # Time the build
        start_time = time.time()
        success, output, error, duration = self.run_command("cargo build --quiet", 300)
        total_time = time.time() - start_time
        
        if success:
            print(f"   ✅ Compilation successful in {total_time:.2f}s")
        else:
            print(f"   ❌ Compilation failed: {error}")
        
        self.performance_metrics["compilation"] = {
            "success": success,
            "duration": total_time,
            "error": error
        }
    
    def test_network_load(self):
        """Test network load handling"""
        print("🌐 Testing network load handling")
        
        def start_node():
            return self.run_command("cargo run --bin playground -- node", 10)
        
        def start_networked_node():
            return self.run_command("cargo run --bin playground -- network --validator", 10)
        
        # Test local node
        print("   Testing local node startup...")
        success1, output1, error1, duration1 = start_node()
        
        # Test networked node
        print("   Testing networked node startup...")
        success2, output2, error2, duration2 = start_networked_node()
        
        print(f"   Local node: {'✅' if success1 else '❌'} ({duration1:.2f}s)")
        print(f"   Networked node: {'✅' if success2 else '❌'} ({duration2:.2f}s)")
        
        self.performance_metrics["network_load"] = {
            "local_node": {"success": success1, "duration": duration1},
            "networked_node": {"success": success2, "duration": duration2}
        }
    
    def test_error_recovery(self):
        """Test error recovery scenarios"""
        print("🔄 Testing error recovery")
        
        error_scenarios = [
            ("Invalid account", "cargo run --bin playground -- account invalid"),
            ("Invalid contract", "cargo run --bin playground -- call 0x999 get_count"),
            ("Invalid storage", "cargo run --bin playground -- storage 0x888 invalid_key"),
            ("Invalid deployment", "cargo run --bin playground -- deploy --lang rust nonexistent.rs")
        ]
        
        recovery_results = []
        for scenario_name, command in error_scenarios:
            success, output, error, duration = self.run_command(command, 30)
            recovery_results.append({
                "scenario": scenario_name,
                "success": success,
                "duration": duration,
                "error": error
            })
            print(f"   {scenario_name}: {'✅' if success else '❌'} ({duration:.2f}s)")
        
        self.performance_metrics["error_recovery"] = recovery_results
    
    def test_concurrent_operations(self):
        """Test concurrent operations"""
        print("🔄 Testing concurrent operations")
        
        def concurrent_operation(operation_id: int):
            operations = [
                "cargo run --bin playground -- account 0x123",
                "cargo run --bin playground -- events",
                "cargo run --bin playground -- storage 0x456 balance",
                "cargo run --bin playground -- call 0x789 get_count"
            ]
            command = operations[operation_id % len(operations)]
            success, output, error, duration = self.run_command(command, 30)
            return {
                "operation_id": operation_id,
                "success": success,
                "duration": duration,
                "error": error
            }
        
        start_time = time.time()
        with ThreadPoolExecutor(max_workers=20) as executor:
            futures = [executor.submit(concurrent_operation, i) for i in range(50)]
            results = [future.result() for future in as_completed(futures)]
        
        total_time = time.time() - start_time
        successful = len([r for r in results if r["success"]])
        
        print(f"   ✅ Successful operations: {successful}/50")
        print(f"   ⏱️ Total time: {total_time:.2f}s")
        print(f"   📊 Operations per second: {50/total_time:.2f}")
        
        self.performance_metrics["concurrent_operations"] = {
            "total_operations": 50,
            "successful": successful,
            "total_time": total_time,
            "ops_per_second": 50/total_time
        }
    
    def generate_stress_report(self):
        """Generate comprehensive stress test report"""
        print("\n📊 Generating Stress Test Report")
        
        report = {
            "timestamp": time.time(),
            "performance_metrics": self.performance_metrics,
            "summary": {
                "total_tests": len(self.performance_metrics),
                "success_rate": 0  # Calculate based on results
            }
        }
        
        # Save report
        with open("stress_test_report.json", "w") as f:
            json.dump(report, f, indent=2)
        
        print(f"📄 Stress test report saved to: stress_test_report.json")
        
        # Print summary
        print(f"\n{'='*60}")
        print(f"🧪 STRESS TEST SUMMARY")
        print(f"{'='*60}")
        
        for test_name, metrics in self.performance_metrics.items():
            print(f"\n📊 {test_name.upper()}:")
            if isinstance(metrics, dict):
                for key, value in metrics.items():
                    print(f"   {key}: {value}")
            elif isinstance(metrics, list):
                for item in metrics:
                    if isinstance(item, dict):
                        for key, value in item.items():
                            print(f"   {key}: {value}")
    
    def run_all_stress_tests(self):
        """Run all stress tests"""
        print("🚀 Starting Contrakt Stress Test Suite")
        print("=" * 60)
        
        start_time = time.time()
        
        # Run all stress tests
        self.test_concurrent_deployments(5)  # Reduced for disk space
        self.test_rapid_cli_calls(20)  # Reduced for disk space
        self.test_memory_usage()
        self.test_compilation_performance()
        self.test_network_load()
        self.test_error_recovery()
        self.test_concurrent_operations()
        
        end_time = time.time()
        duration = end_time - start_time
        
        print(f"\n⏱️ Total stress test duration: {duration:.2f} seconds")
        
        # Generate final report
        self.generate_stress_report()

def main():
    """Main stress test runner"""
    if len(sys.argv) > 1 and sys.argv[1] == "--help":
        print("Contrakt Stress Test Suite")
        print("Usage: python stress_test.py [--help]")
        print("This suite performs comprehensive stress testing of the Contrakt platform")
        return
    
    # Check if we're in the right directory
    if not os.path.exists("Cargo.toml"):
        print("❌ Error: Please run this script from the contrakt root directory")
        sys.exit(1)
    
    # Run the stress test suite
    stress_suite = StressTestSuite()
    stress_suite.run_all_stress_tests()

if __name__ == "__main__":
    main()
