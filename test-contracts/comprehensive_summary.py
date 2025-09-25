#!/usr/bin/env python3
"""
Comprehensive Test Summary for All Contrakt Contracts
Combines results from all test suites into a comprehensive report
"""

import json
import time
from typing import Dict, List, Any

def load_test_report(filename: str) -> Dict[str, Any]:
    """Load a test report from JSON file"""
    try:
        with open(filename, 'r') as f:
            return json.load(f)
    except FileNotFoundError:
        print(f"Warning: {filename} not found")
        return {}
    except json.JSONDecodeError:
        print(f"Warning: {filename} is not valid JSON")
        return {}

def generate_comprehensive_summary():
    """Generate comprehensive summary of all test results"""
    print("🚀 COMPREHENSIVE TEST SUMMARY FOR ALL CONTRAKT CONTRACTS")
    print("=" * 80)
    
    # Load all test reports
    enhanced_test = load_test_report("enhanced_test_report.json")
    stress_test = load_test_report("enhanced_stress_report.json")
    integration_test = load_test_report("integration_test_report.json")
    
    # Calculate overall statistics
    total_tests = 0
    total_passed = 0
    total_failed = 0
    total_errors = 0
    
    if enhanced_test:
        total_tests += enhanced_test["summary"]["total_tests"]
        total_passed += enhanced_test["summary"]["passed"]
        total_failed += enhanced_test["summary"]["failed"]
        total_errors += enhanced_test["summary"]["errors"]
    
    if stress_test:
        total_tests += stress_test["summary"]["total_tests"]
        total_passed += stress_test["summary"]["passed"]
        total_failed += stress_test["summary"]["failed"]
        total_errors += stress_test["summary"]["errors"]
    
    if integration_test:
        total_tests += integration_test["summary"]["total_tests"]
        total_passed += integration_test["summary"]["passed"]
        total_failed += integration_test["summary"]["failed"]
        total_errors += integration_test["summary"]["errors"]
    
    overall_success_rate = (total_passed / total_tests * 100) if total_tests > 0 else 0
    
    print(f"\n🎯 OVERALL SUMMARY:")
    print(f"  Total Tests: {total_tests}")
    print(f"  Passed: {total_passed} ✅")
    print(f"  Failed: {total_failed} ❌")
    print(f"  Errors: {total_errors} 💥")
    print(f"  Overall Success Rate: {overall_success_rate:.2f}%")
    
    # Test suite breakdown
    print(f"\n📊 TEST SUITE BREAKDOWN:")
    if enhanced_test:
        print(f"  Enhanced Test Suite: {enhanced_test['summary']['success_rate']}% ({enhanced_test['summary']['passed']}/{enhanced_test['summary']['total_tests']})")
    if stress_test:
        print(f"  Stress Test Suite: {stress_test['summary']['success_rate']}% ({stress_test['summary']['passed']}/{stress_test['summary']['total_tests']})")
    if integration_test:
        print(f"  Integration Test Suite: {integration_test['summary']['success_rate']}% ({integration_test['summary']['passed']}/{integration_test['summary']['total_tests']})")
    
    # Language performance summary
    print(f"\n🌍 LANGUAGE PERFORMANCE SUMMARY:")
    if enhanced_test and "language_breakdown" in enhanced_test:
        for lang, stats in enhanced_test["language_breakdown"].items():
            lang_success_rate = (stats["passed"] / stats["total"] * 100) if stats["total"] > 0 else 0
            print(f"  {lang}: {lang_success_rate:.1f}% ({stats['passed']}/{stats['total']})")
    
    # Contract type performance
    print(f"\n📋 CONTRACT TYPE PERFORMANCE:")
    if enhanced_test and "contract_breakdown" in enhanced_test:
        for contract_type, stats in enhanced_test["contract_breakdown"].items():
            contract_success_rate = (stats["passed"] / stats["total"] * 100) if stats["total"] > 0 else 0
            print(f"  {contract_type}: {contract_success_rate:.1f}% ({stats['passed']}/{stats['total']})")
    
    # Performance metrics
    print(f"\n⚡ PERFORMANCE METRICS:")
    if stress_test and "summary" in stress_test:
        print(f"  Average Throughput: {stress_test['summary']['average_throughput']} ops/sec")
        print(f"  Average Memory Usage: {stress_test['summary']['average_memory']} MB")
        print(f"  Total Execution Time: {stress_test['summary']['total_time']}s")
    
    # Integration ecosystem performance
    print(f"\n🔗 INTEGRATION ECOSYSTEM PERFORMANCE:")
    if integration_test and "ecosystem_breakdown" in integration_test:
        for ecosystem, stats in integration_test["ecosystem_breakdown"].items():
            if ecosystem != "Unknown":
                ecosystem_success_rate = (stats["passed"] / stats["total"] * 100) if stats["total"] > 0 else 0
                print(f"  {ecosystem}: {ecosystem_success_rate:.1f}% ({stats['passed']}/{stats['total']})")
    
    # Key findings
    print(f"\n🔍 KEY FINDINGS:")
    
    # Best performing language
    if enhanced_test and "language_breakdown" in enhanced_test:
        best_lang = max(enhanced_test["language_breakdown"].items(), 
                       key=lambda x: (x[1]["passed"] / x[1]["total"] * 100) if x[1]["total"] > 0 else 0)
        print(f"  🏆 Best Performing Language: {best_lang[0]} ({best_lang[1]['passed']}/{best_lang[1]['total']})")
    
    # Best performing contract type
    if enhanced_test and "contract_breakdown" in enhanced_test:
        best_contract = max(enhanced_test["contract_breakdown"].items(), 
                           key=lambda x: (x[1]["passed"] / x[1]["total"] * 100) if x[1]["total"] > 0 else 0)
        print(f"  🏆 Best Performing Contract Type: {best_contract[0]} ({best_contract[1]['passed']}/{best_contract[1]['total']})")
    
    # Performance insights
    if stress_test and "language_performance" in stress_test:
        best_perf_lang = max(stress_test["language_performance"].items(), 
                           key=lambda x: x[1].get("avg_throughput", 0))
        print(f"  🚀 Highest Throughput Language: {best_perf_lang[0]} ({best_perf_lang[1].get('avg_throughput', 0):.2f} ops/sec)")
    
    # Integration insights
    if integration_test and "ecosystem_breakdown" in integration_test:
        best_ecosystem = max(integration_test["ecosystem_breakdown"].items(), 
                           key=lambda x: (x[1]["passed"] / x[1]["total"] * 100) if x[1]["total"] > 0 else 0)
        if best_ecosystem[0] != "Unknown":
            print(f"  🔗 Best Integrated Ecosystem: {best_ecosystem[0]} ({best_ecosystem[1]['passed']}/{best_ecosystem[1]['total']})")
    
    # Recommendations
    print(f"\n💡 RECOMMENDATIONS:")
    
    if overall_success_rate >= 90:
        print("  ✅ Excellent overall performance! The Contrakt platform is production-ready.")
    elif overall_success_rate >= 80:
        print("  ✅ Good overall performance! Minor improvements recommended.")
    elif overall_success_rate >= 70:
        print("  ⚠️  Moderate performance. Some areas need improvement.")
    else:
        print("  ❌ Performance needs significant improvement.")
    
    # Specific recommendations based on test results
    if enhanced_test and enhanced_test["summary"]["success_rate"] < 90:
        print("  📝 Consider improving individual contract test coverage.")
    
    if stress_test and stress_test["summary"]["average_throughput"] < 1000:
        print("  📝 Consider optimizing contract performance.")
    
    if integration_test and integration_test["summary"]["success_rate"] < 80:
        print("  📝 Consider improving cross-contract integration.")
    
    # Save comprehensive summary
    summary_data = {
        "overall_summary": {
            "total_tests": total_tests,
            "total_passed": total_passed,
            "total_failed": total_failed,
            "total_errors": total_errors,
            "overall_success_rate": overall_success_rate
        },
        "test_suite_results": {
            "enhanced_test": enhanced_test.get("summary", {}),
            "stress_test": stress_test.get("summary", {}),
            "integration_test": integration_test.get("summary", {})
        },
        "language_performance": enhanced_test.get("language_breakdown", {}),
        "contract_performance": enhanced_test.get("contract_breakdown", {}),
        "stress_performance": stress_test.get("language_performance", {}),
        "integration_performance": integration_test.get("ecosystem_breakdown", {}),
        "generated_at": time.time()
    }
    
    with open("comprehensive_summary.json", "w") as f:
        json.dump(summary_data, f, indent=2)
    
    print(f"\n💾 Comprehensive summary saved to: comprehensive_summary.json")
    
    return overall_success_rate

def main():
    """Main comprehensive summary generator"""
    success_rate = generate_comprehensive_summary()
    
    if success_rate >= 80:
        print(f"\n🎉 Comprehensive testing completed successfully! ({success_rate:.2f}% overall success rate)")
        return 0
    elif success_rate >= 70:
        print(f"\n⚠️  Comprehensive testing completed with warnings ({success_rate:.2f}% overall success rate)")
        return 1
    else:
        print(f"\n❌ Comprehensive testing failed ({success_rate:.2f}% overall success rate)")
        return 2

if __name__ == "__main__":
    import sys
    sys.exit(main())
