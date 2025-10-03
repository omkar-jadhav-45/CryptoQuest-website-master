# 🤝 Contributing to CryptoQuest

Thank you for your interest in contributing to **CryptoQuest**! This document provides guidelines and information for contributors.

## 📋 Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Contributing Guidelines](#contributing-guidelines)
- [Pull Request Process](#pull-request-process)
- [Issue Reporting](#issue-reporting)
- [Coding Standards](#coding-standards)
- [Testing Requirements](#testing-requirements)
- [Documentation](#documentation)

---

## 🤝 Code of Conduct

### Our Pledge

We are committed to making participation in this project a harassment-free experience for everyone, regardless of:
- Age, body size, disability, ethnicity, gender identity and expression
- Level of experience, nationality, personal appearance, race, religion
- Sexual identity and orientation

### Expected Behavior

- **Be respectful** and inclusive in your communication
- **Be collaborative** and help others learn
- **Be constructive** with feedback and criticism
- **Focus on what's best** for the community and project

### Unacceptable Behavior

- Harassment, trolling, or discriminatory language
- Personal attacks or political discussions
- Spam, self-promotion, or off-topic content
- Sharing private information without permission

---

## 🚀 Getting Started

### Prerequisites

Before contributing, ensure you have:

- **Node.js** 16+ and npm 7+
- **Git** for version control
- **Rust** 1.90+ (for Rust components)
- **Code Editor** (VS Code recommended)

### First Time Setup

1. **Fork the Repository**
   ```bash
   # Click the "Fork" button on GitHub
   ```

2. **Clone Your Fork**
   ```bash
   git clone https://github.com/YOUR_USERNAME/cryptoquest.git
   cd cryptoquest
   ```

3. **Add Upstream Remote**
   ```bash
   git remote add upstream https://github.com/omkar-jadhav/cryptoquest.git
   ```

4. **Install Dependencies**
   ```bash
   npm install
   ```

5. **Verify Setup**
   ```bash
   npm start  # Should open development server
   npm test   # Should run tests successfully
   ```

---

## 💻 Development Setup

### Environment Configuration

1. **Create Environment File**
   ```bash
   cp .env.example .env
   ```

2. **Configure API Keys** (Optional)
   ```env
   REACT_APP_COINGECKO_API_KEY=your_api_key_here
   REACT_APP_DEBUG=true
   ```

### Development Commands

| Command | Description |
|---------|-------------|
| `npm start` | Start development server |
| `npm test` | Run test suite |
| `npm run build` | Build for production |
| `npm run lint` | Run ESLint |
| `cargo test` | Run Rust tests |
| `cargo fmt` | Format Rust code |

---

## 📝 Contributing Guidelines

### Types of Contributions

We welcome these types of contributions:

#### 🐛 **Bug Fixes**
- Fix existing functionality issues
- Improve error handling
- Resolve performance problems

#### ✨ **New Features**
- Add new cryptocurrency tracking features
- Enhance user interface components
- Implement new Rust system programming examples
- Add new API integrations

#### 📚 **Documentation**
- Improve README and setup guides
- Add code comments and documentation
- Create tutorials and examples
- Update API documentation

#### 🎨 **UI/UX Improvements**
- Enhance visual design
- Improve user experience
- Make responsive design improvements
- Add accessibility features

#### ⚡ **Performance Optimizations**
- Optimize React components
- Improve Rust code performance
- Reduce bundle size
- Enhance loading times

### Contribution Workflow

1. **Check Existing Issues**
   - Look for existing issues related to your contribution
   - Comment on issues you want to work on

2. **Create New Issue** (if needed)
   - Describe the problem or feature request
   - Wait for maintainer feedback before starting work

3. **Create Feature Branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

4. **Make Changes**
   - Follow coding standards
   - Add tests for new functionality
   - Update documentation

5. **Commit Changes**
   ```bash
   git add .
   git commit -m "feat: add new cryptocurrency tracking feature"
   ```

6. **Push and Create PR**
   ```bash
   git push origin feature/your-feature-name
   # Create pull request on GitHub
   ```

---

## 🔄 Pull Request Process

### Before Submitting

- [ ] **Tests pass**: `npm test` and `cargo test`
- [ ] **Build succeeds**: `npm run build`
- [ ] **Code formatted**: Use Prettier/ESLint for JS, `cargo fmt` for Rust
- [ ] **Documentation updated**: README, comments, etc.
- [ ] **No merge conflicts**: Rebase if needed

### PR Title Format

Use conventional commit format:
```
type(scope): description

Examples:
feat(ui): add dark mode toggle
fix(api): resolve rate limiting issue
docs(readme): update installation guide
perf(rust): optimize database queries
```

### PR Description Template

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature  
- [ ] Breaking change
- [ ] Documentation update

## Testing
- [ ] Tests added/updated
- [ ] Manual testing completed
- [ ] No breaking changes

## Screenshots
Add screenshots for UI changes

## Related Issues
Closes #123
Related to #456
```

### Review Process

1. **Automated Checks**: CI/CD pipeline runs tests and builds
2. **Code Review**: Maintainer reviews code quality and functionality
3. **Feedback**: Address any requested changes
4. **Approval**: PR approved and merged by maintainer

---

## 🐛 Issue Reporting

### Bug Reports

When reporting bugs, include:

- **Clear title** describing the issue
- **Steps to reproduce** the problem
- **Expected vs actual behavior**
- **Environment details** (OS, browser, versions)
- **Screenshots** if applicable
- **Error messages** or console logs

### Feature Requests

For new features, include:

- **Problem description** you're trying to solve
- **Proposed solution** with details
- **Alternative solutions** considered
- **Use cases** and examples
- **Impact assessment** on existing functionality

---

## 📏 Coding Standards

### JavaScript/React Standards

#### File Organization
```
src/
├── components/           # Reusable UI components
├── pages/               # Page-level components
├── config/              # Configuration files
├── utils/               # Utility functions
└── __tests__/           # Test files
```

#### Naming Conventions
- **Components**: PascalCase (`CoinCard.js`)
- **Files**: camelCase (`apiConfig.js`)
- **Variables**: camelCase (`cryptoData`)
- **Constants**: UPPER_SNAKE_CASE (`API_BASE_URL`)

#### Code Style
```javascript
// ✅ Good
const CoinCard = ({ coin, currency }) => {
  const { name, current_price } = coin;
  
  return (
    <Card>
      <Typography variant="h6">{name}</Typography>
      <Typography>{formatPrice(current_price, currency)}</Typography>
    </Card>
  );
};

// ❌ Avoid
const coincard = (props) => {
  return <div>{props.coin.name}: {props.coin.current_price}</div>
}
```

### Rust Standards

#### File Organization
```
src/
├── api_integration.rs    # API client modules
├── sql_database.rs       # Database operations
├── system_programming.rs # System-level operations
└── lib.rs               # Library definitions
```

#### Naming Conventions
- **Functions**: snake_case (`fetch_coin_data`)
- **Types**: PascalCase (`CoinData`)
- **Constants**: UPPER_SNAKE_CASE (`MAX_RETRIES`)
- **Modules**: snake_case (`api_client`)

#### Code Style
```rust
// ✅ Good
pub async fn fetch_coin_data(coin_id: &str) -> Result<CoinData, ApiError> {
    let url = format!("{}/coins/{}", API_BASE_URL, coin_id);
    let response = CLIENT.get(&url).send().await?;
    let coin_data: CoinData = response.json().await?;
    Ok(coin_data)
}

// ❌ Avoid
pub fn fetchCoinData(coinId: String) -> CoinData {
    // Implementation without proper error handling
}
```

### Git Commit Standards

Use [Conventional Commits](https://www.conventionalcommits.org/):

```bash
# Format
type(scope): description

# Types
feat:     # New feature
fix:      # Bug fix
docs:     # Documentation
style:    # Formatting, no code change
refactor: # Code change that neither fixes bug nor adds feature
perf:     # Performance improvement
test:     # Adding tests
chore:    # Maintenance

# Examples
feat(api): add historical price data endpoint
fix(ui): resolve mobile responsive layout issue
docs(readme): add installation troubleshooting guide
perf(rust): optimize concurrent processing performance
```

---

## 🧪 Testing Requirements

### Frontend Testing

#### Unit Tests
```javascript
// CoinCard.test.js
import { render, screen } from '@testing-library/react';
import CoinCard from '../CoinCard';

test('renders coin name and price', () => {
  const mockCoin = {
    name: 'Bitcoin',
    current_price: 50000,
    symbol: 'btc'
  };
  
  render(<CoinCard coin={mockCoin} currency="usd" />);
  
  expect(screen.getByText('Bitcoin')).toBeInTheDocument();
  expect(screen.getByText('$50,000')).toBeInTheDocument();
});
```

#### Integration Tests
- Test API integration with mock data
- Test component interactions
- Test routing functionality

### Backend Testing (Rust)

#### Unit Tests
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_coin_data() {
        let coin_data = fetch_coin_data("bitcoin").await;
        assert!(coin_data.is_ok());
        
        let data = coin_data.unwrap();
        assert_eq!(data.id, "bitcoin");
        assert!(data.current_price > 0.0);
    }
}
```

#### Performance Tests
- Benchmark critical operations
- Test concurrent processing
- Memory usage validation

---

## 📚 Documentation

### Code Documentation

#### JavaScript/React
```javascript
/**
 * Formats cryptocurrency price based on currency
 * @param {number} price - The price value
 * @param {string} currency - Currency code (usd, eur, etc.)
 * @returns {string} Formatted price string
 */
const formatPrice = (price, currency) => {
  // Implementation
};
```

#### Rust
```rust
/// Fetches cryptocurrency data from external API
/// 
/// # Arguments
/// 
/// * `coin_id` - The identifier of the cryptocurrency
/// 
/// # Returns
/// 
/// * `Result<CoinData, ApiError>` - Coin data or error
/// 
/// # Examples
/// 
/// ```
/// let bitcoin_data = fetch_coin_data("bitcoin").await?;
/// println!("Bitcoin price: {}", bitcoin_data.current_price);
/// ```
pub async fn fetch_coin_data(coin_id: &str) -> Result<CoinData, ApiError> {
    // Implementation
}
```

### README Updates

When adding features, update:
- Feature list in README
- Installation instructions (if changed)
- Usage examples
- API documentation

---

## 🏆 Recognition

### Contributors

All contributors will be recognized in:
- **README.md** contributors section
- **CHANGELOG.md** for significant contributions
- **GitHub contributors** page
- **Project documentation**

### Contribution Types

We recognize various contribution types:
- 💻 **Code**: Direct code contributions
- 📖 **Documentation**: Documentation improvements
- 🐛 **Bug Reports**: Quality bug reports
- 💡 **Ideas**: Feature suggestions and discussions
- 🎨 **Design**: UI/UX improvements
- 🔍 **Review**: Code review participation

---

## ❓ Questions and Support

### Getting Help

- **GitHub Issues**: For bugs and feature requests
- **GitHub Discussions**: For questions and general discussion
- **Email**: omkarnjadhav6898.in@gmail.com for direct contact

### Communication Guidelines

- **Be specific** about your question or issue
- **Provide context** and relevant details
- **Search existing** issues and discussions first
- **Be patient** - maintainers volunteer their time

---

## 📄 License

By contributing to CryptoQuest, you agree that your contributions will be licensed under the [MIT License](LICENSE).

---

**Thank you for contributing to CryptoQuest! 🚀**

Your contributions help make this project better for everyone in the cryptocurrency and system programming community.

---

**Maintainer**: Omkar Jadhav (omkarnjadhav6898.in@gmail.com)  
**Last Updated**: October 2025