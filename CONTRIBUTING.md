# Contributing to Contrakt

Thank you for your interest in contributing to Contrakt! This document provides guidelines and information for contributors.

## 🚀 Getting Started

### Prerequisites

- Rust 1.70+
- Git
- Basic understanding of blockchain concepts
- Familiarity with smart contracts

### Development Setup

1. **Fork and Clone**
   ```bash
   git clone https://github.com/your-username/contrakt.git
   cd contrakt
   ```

2. **Build the Project**
   ```bash
   cargo build
   cargo test
   ```

3. **Run Linting**
   ```bash
   cargo clippy
   cargo fmt
   ```

## 📋 Contribution Guidelines

### Code Style

- Follow Rust conventions and idioms
- Use `cargo fmt` for consistent formatting
- Use `cargo clippy` for linting
- Write comprehensive documentation
- Include tests for new functionality

### Commit Messages

Use conventional commit format:

```
type(scope): description

[optional body]

[optional footer]
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes
- `refactor`: Code refactoring
- `test`: Test additions/changes
- `chore`: Maintenance tasks

Examples:
```
feat(runtime): add gas metering for WASM execution
fix(compiler): resolve Python to WASM compilation issue
docs(sdk): update storage API documentation
```

### Pull Request Process

1. **Create a Feature Branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make Your Changes**
   - Write clean, well-documented code
   - Add tests for new functionality
   - Update documentation as needed

3. **Test Your Changes**
   ```bash
   cargo test
   cargo clippy
   cargo fmt --check
   ```

4. **Commit Your Changes**
   ```bash
   git add .
   git commit -m "feat(module): add your feature"
   ```

5. **Push and Create PR**
   ```bash
   git push origin feature/your-feature-name
   ```

## 🏗️ Project Structure

### Core Modules

- **`runtime/`**: WASM runtime and blockchain state
- **`compiler/`**: Multi-language compilers
- **`sdk/`**: Smart contract SDK
- **`network/`**: P2P networking and consensus
- **`web/`**: Web IDE and explorer

### Adding New Features

1. **New Language Support**
   - Add compiler in `compiler/newlang/`
   - Implement `CompilerAdapter` trait
   - Add tests and documentation

2. **New Consensus Algorithm**
   - Implement in `consensus/`
   - Add configuration options
   - Update network module

3. **New Contract Types**
   - Add to `flagship-contracts/`
   - Include comprehensive tests
   - Update documentation

## 🧪 Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run specific module tests
cargo test -p contrakt-runtime
cargo test -p contrakt-sdk

# Run integration tests
cargo test --test integration

# Run with coverage
cargo tarpaulin
```

### Writing Tests

- Unit tests for individual functions
- Integration tests for module interactions
- Property-based tests for complex logic
- Performance tests for critical paths

Example:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_transfer() {
        let mut token = TokenContract::new();
        assert!(token.transfer("alice", "bob", 100));
        assert_eq!(token.balance_of("alice"), 900);
        assert_eq!(token.balance_of("bob"), 100);
    }
}
```

## 📚 Documentation

### Code Documentation

- Document all public APIs
- Use rustdoc conventions
- Include examples in documentation
- Keep documentation up-to-date

Example:
```rust
/// Transfers tokens from one account to another
/// 
/// # Arguments
/// * `to` - Recipient address
/// * `amount` - Amount to transfer
/// 
/// # Returns
/// * `true` if transfer successful, `false` otherwise
/// 
/// # Example
/// ```
/// let mut token = TokenContract::new();
/// assert!(token.transfer("alice", "bob", 100));
/// ```
pub fn transfer(&mut self, to: &str, amount: u64) -> bool {
    // Implementation
}
```

### README Updates

- Update README.md for new features
- Add examples and usage patterns
- Keep installation instructions current
- Update architecture diagrams

## 🐛 Bug Reports

### Reporting Bugs

Use the GitHub issue template:

1. **Title**: Clear, descriptive title
2. **Description**: Detailed problem description
3. **Steps to Reproduce**: Clear reproduction steps
4. **Expected Behavior**: What should happen
5. **Actual Behavior**: What actually happens
6. **Environment**: OS, Rust version, etc.
7. **Additional Context**: Screenshots, logs, etc.

### Bug Fix Process

1. Reproduce the bug
2. Write a failing test
3. Fix the bug
4. Ensure test passes
5. Submit PR with test

## 🚀 Feature Requests

### Requesting Features

1. Check existing issues first
2. Use the feature request template
3. Provide clear use case
4. Include implementation ideas if possible
5. Consider backward compatibility

### Implementing Features

1. Discuss in issue comments first
2. Get approval from maintainers
3. Implement with tests
4. Update documentation
5. Submit PR

## 🔒 Security

### Security Issues

For security vulnerabilities:

1. **DO NOT** create public issues
2. Email security@contrakt.dev
3. Include detailed description
4. Provide reproduction steps
5. Wait for response before disclosure

### Security Best Practices

- Follow secure coding practices
- Validate all inputs
- Use safe cryptographic libraries
- Avoid unsafe code when possible
- Regular security audits

## 📊 Performance

### Performance Guidelines

- Profile before optimizing
- Use appropriate data structures
- Avoid unnecessary allocations
- Consider async/await patterns
- Benchmark critical paths

### Performance Testing

```bash
# Run benchmarks
cargo bench

# Profile with perf
cargo build --release
perf record ./target/release/contrakt
perf report
```

## 🤝 Community

### Getting Help

- GitHub Discussions for questions
- Discord for real-time chat
- Stack Overflow with `contrakt` tag
- Documentation for reference

### Code of Conduct

- Be respectful and inclusive
- Focus on constructive feedback
- Help others learn and grow
- Follow the [Contributor Covenant](CODE_OF_CONDUCT.md)

## 📝 License

By contributing to Contrakt, you agree that your contributions will be licensed under the MIT License.

## 🙏 Recognition

Contributors will be:
- Listed in CONTRIBUTORS.md
- Mentioned in release notes
- Invited to maintainer team (for significant contributions)

---

Thank you for contributing to Contrakt! Together, we're building the future of smart contracts. 🚀
