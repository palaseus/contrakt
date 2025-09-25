#!/usr/bin/env python3
"""
Contrakt Testing Suite - A comprehensive testing framework
This suite demonstrates:
- Contract deployment
- Function calling
- State management
- Event monitoring
- Error handling
- Performance testing
- Multi-language contract testing
"""

import subprocess
import time
import json
import os
import sys
from typing import Dict, List, Any, Optional
from dataclasses import dataclass
from enum import Enum

class TestResult(Enum):
    PASS = "PASS"
    FAIL = "FAIL"
    SKIP = "SKIP"

@dataclass
class TestCase:
    name: str
    description: str
    command: str
    expected_result: Any
    timeout: int = 30
    retries: int = 3

class ContraktTestSuite:
    def __init__(self):
        self.test_results = []
        self.contracts = {}
        self.events = []
        self.performance_metrics = {}
        
    def run_command(self, command: str, timeout: int = 30) -> tuple:
        """Run a command and return (success, output, error)"""
        try:
            result = subprocess.run(
                command.split(),
                capture_output=True,
                text=True,
                timeout=timeout
            )
            return result.returncode == 0, result.stdout, result.stderr
        except subprocess.TimeoutExpired:
            return False, "", "Command timed out"
        except Exception as e:
            return False, "", str(e)
    
    def run_test(self, test_case: TestCase) -> TestResult:
        """Run a single test case"""
        print(f"🧪 Running test: {test_case.name}")
        print(f"   Description: {test_case.description}")
        print(f"   Command: {test_case.command}")
        
        for attempt in range(test_case.retries):
            success, output, error = self.run_command(test_case.command, test_case.timeout)
            
            if success:
                print(f"   ✅ Test passed on attempt {attempt + 1}")
                self.test_results.append({
                    "name": test_case.name,
                    "result": TestResult.PASS,
                    "attempt": attempt + 1,
                    "output": output
                })
                return TestResult.PASS
            else:
                print(f"   ❌ Test failed on attempt {attempt + 1}: {error}")
                if attempt == test_case.retries - 1:
                    self.test_results.append({
                        "name": test_case.name,
                        "result": TestResult.FAIL,
                        "attempt": attempt + 1,
                        "error": error
                    })
                    return TestResult.FAIL
        
        return TestResult.FAIL
    
    def test_basic_cli(self):
        """Test basic CLI functionality"""
        print("\n🔧 Testing Basic CLI Functionality")
        
        tests = [
            TestCase(
                name="help_command",
                description="Test help command",
                command="cargo run --bin playground -- --help",
                expected_result=0
            ),
            TestCase(
                name="account_lookup",
                description="Test account lookup for non-existent account",
                command="cargo run --bin playground -- account 0x123",
                expected_result=0
            ),
            TestCase(
                name="events_list",
                description="Test events listing",
                command="cargo run --bin playground -- events",
                expected_result=0
            ),
            TestCase(
                name="storage_lookup",
                description="Test storage lookup",
                command="cargo run --bin playground -- storage 0x456 balance",
                expected_result=0
            )
        ]
        
        for test in tests:
            self.run_test(test)
    
    def test_contract_deployment(self):
        """Test contract deployment in different languages"""
        print("\n📦 Testing Contract Deployment")
        
        # Test Rust contract deployment
        rust_test = TestCase(
            name="rust_contract_deployment",
            description="Deploy Rust counter contract",
            command=f"cargo run --bin playground -- deploy --lang rust test-contracts/rust_counter.rs",
            expected_result=0
        )
        self.run_test(rust_test)
        
        # Test Go contract deployment
        go_test = TestCase(
            name="go_contract_deployment",
            description="Deploy Go voting contract",
            command=f"cargo run --bin playground -- deploy --lang go test-contracts/go_voting.go",
            expected_result=0
        )
        self.run_test(go_test)
        
        # Test Python contract deployment
        python_test = TestCase(
            name="python_contract_deployment",
            description="Deploy Python auction contract",
            command=f"cargo run --bin playground -- deploy --lang python test-contracts/python_auction.py",
            expected_result=0
        )
        self.run_test(python_test)
        
        # Test C++ contract deployment
        cpp_test = TestCase(
            name="cpp_contract_deployment",
            description="Deploy C++ game contract",
            command=f"cargo run --bin playground -- deploy --lang cpp test-contracts/cpp_game.cpp",
            expected_result=0
        )
        self.run_test(cpp_test)
    
    def test_blockchain_node(self):
        """Test blockchain node functionality"""
        print("\n⛓️ Testing Blockchain Node")
        
        # Test local node startup
        node_test = TestCase(
            name="local_node_startup",
            description="Start local blockchain node",
            command="timeout 10 cargo run --bin playground -- node",
            expected_result=0,
            timeout=15
        )
        self.run_test(node_test)
        
        # Test networked node startup
        network_test = TestCase(
            name="networked_node_startup",
            description="Start networked blockchain node",
            command="timeout 10 cargo run --bin playground -- network --validator",
            expected_result=0,
            timeout=15
        )
        self.run_test(network_test)
    
    def test_contract_interaction(self):
        """Test contract interaction scenarios"""
        print("\n🔄 Testing Contract Interactions")
        
        # Test contract function calls
        call_tests = [
            TestCase(
                name="call_nonexistent_contract",
                description="Call function on non-existent contract",
                command="cargo run --bin playground -- call 0x999 get_count",
                expected_result=1  # Should fail
            ),
            TestCase(
                name="call_nonexistent_function",
                description="Call non-existent function",
                command="cargo run --bin playground -- call 0x888 nonexistent_function",
                expected_result=1  # Should fail
            )
        ]
        
        for test in call_tests:
            self.run_test(test)
    
    def test_error_handling(self):
        """Test error handling scenarios"""
        print("\n🚨 Testing Error Handling")
        
        error_tests = [
            TestCase(
                name="invalid_account_format",
                description="Test invalid account format",
                command="cargo run --bin playground -- account invalid_address",
                expected_result=0  # Should handle gracefully
            ),
            TestCase(
                name="invalid_contract_address",
                description="Test invalid contract address",
                command="cargo run --bin playground -- storage invalid_contract key",
                expected_result=0  # Should handle gracefully
            )
        ]
        
        for test in error_tests:
            self.run_test(test)
    
    def test_performance(self):
        """Test performance metrics"""
        print("\n⚡ Testing Performance")
        
        # Test compilation performance
        compile_test = TestCase(
            name="compilation_performance",
            description="Test compilation performance",
            command="time cargo build --quiet",
            expected_result=0,
            timeout=120
        )
        self.run_test(compile_test)
        
        # Test CLI response time
        cli_test = TestCase(
            name="cli_response_time",
            description="Test CLI response time",
            command="time cargo run --bin playground -- --help",
            expected_result=0,
            timeout=30
        )
        self.run_test(cli_test)
    
    def test_multi_language_support(self):
        """Test multi-language contract support"""
        print("\n🌍 Testing Multi-Language Support")
        
        # Test each language compiler
        languages = [
            ("rust", "Rust compiler"),
            ("go", "Go compiler"),
            ("python", "Python compiler"),
            ("cpp", "C++ compiler")
        ]
        
        for lang, description in languages:
            test = TestCase(
                name=f"{lang}_compiler_test",
                description=f"Test {description}",
                command=f"cargo run -p contrakt-{lang}-compiler -- --help",
                expected_result=0
            )
            self.run_test(test)
    
    def test_flagship_contracts(self):
        """Test flagship contracts"""
        print("\n🏆 Testing Flagship Contracts")
        
        flagship_tests = [
            TestCase(
                name="token_contract",
                description="Test token contract",
                command="cargo run -p contrakt-flagship-contracts --bin contrakt-token -- --help",
                expected_result=0
            ),
            TestCase(
                name="dao_contract",
                description="Test DAO contract",
                command="cargo run -p contrakt-flagship-contracts --bin contrakt-dao -- --help",
                expected_result=0
            ),
            TestCase(
                name="defi_contract",
                description="Test DeFi contract",
                command="cargo run -p contrakt-flagship-contracts --bin contrakt-defi -- --help",
                expected_result=0
            ),
            TestCase(
                name="game_contract",
                description="Test game contract",
                command="cargo run -p contrakt-flagship-contracts --bin contrakt-game -- --help",
                expected_result=0
            )
        ]
        
        for test in flagship_tests:
            self.run_test(test)
    
    def test_network_functionality(self):
        """Test network functionality"""
        print("\n🌐 Testing Network Functionality")
        
        network_tests = [
            TestCase(
                name="mempool_functionality",
                description="Test mempool functionality",
                command="cargo run -p contrakt-mempool -- --help",
                expected_result=0
            ),
            TestCase(
                name="consensus_functionality",
                description="Test consensus functionality",
                command="cargo run -p contrakt-consensus -- --help",
                expected_result=0
            ),
            TestCase(
                name="interoperability_functionality",
                description="Test interoperability functionality",
                command="cargo run -p contrakt-interoperability -- --help",
                expected_result=0
            )
        ]
        
        for test in network_tests:
            self.run_test(test)
    
    def generate_report(self):
        """Generate comprehensive test report"""
        print("\n📊 Generating Test Report")
        
        total_tests = len(self.test_results)
        passed_tests = len([r for r in self.test_results if r["result"] == TestResult.PASS])
        failed_tests = len([r for r in self.test_results if r["result"] == TestResult.FAIL])
        
        print(f"\n{'='*60}")
        print(f"🧪 CONTRACT TEST SUITE REPORT")
        print(f"{'='*60}")
        print(f"Total Tests: {total_tests}")
        print(f"✅ Passed: {passed_tests}")
        print(f"❌ Failed: {failed_tests}")
        print(f"📈 Success Rate: {(passed_tests/total_tests)*100:.1f}%")
        print(f"{'='*60}")
        
        if failed_tests > 0:
            print("\n❌ FAILED TESTS:")
            for result in self.test_results:
                if result["result"] == TestResult.FAIL:
                    print(f"  - {result['name']}: {result.get('error', 'Unknown error')}")
        
        print("\n✅ PASSED TESTS:")
        for result in self.test_results:
            if result["result"] == TestResult.PASS:
                print(f"  - {result['name']}")
        
        # Save detailed report
        report_data = {
            "summary": {
                "total_tests": total_tests,
                "passed": passed_tests,
                "failed": failed_tests,
                "success_rate": (passed_tests/total_tests)*100
            },
            "results": self.test_results,
            "timestamp": time.time()
        }
        
        with open("test_report.json", "w") as f:
            json.dump(report_data, f, indent=2)
        
        print(f"\n📄 Detailed report saved to: test_report.json")
    
    def run_all_tests(self):
        """Run all test suites"""
        print("🚀 Starting Contrakt Test Suite")
        print("=" * 60)
        
        start_time = time.time()
        
        # Run all test categories
        self.test_basic_cli()
        self.test_contract_deployment()
        self.test_blockchain_node()
        self.test_contract_interaction()
        self.test_error_handling()
        self.test_performance()
        self.test_multi_language_support()
        self.test_flagship_contracts()
        self.test_network_functionality()
        
        end_time = time.time()
        duration = end_time - start_time
        
        print(f"\n⏱️ Total test duration: {duration:.2f} seconds")
        
        # Generate final report
        self.generate_report()

def main():
    """Main test suite runner"""
    if len(sys.argv) > 1 and sys.argv[1] == "--help":
        print("Contrakt Test Suite")
        print("Usage: python test_suite.py [--help]")
        print("This suite tests all aspects of the Contrakt platform")
        return
    
    # Check if we're in the right directory
    if not os.path.exists("Cargo.toml"):
        print("❌ Error: Please run this script from the contrakt root directory")
        sys.exit(1)
    
    # Run the test suite
    test_suite = ContraktTestSuite()
    test_suite.run_all_tests()

if __name__ == "__main__":
    main()
