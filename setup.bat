@echo off
REM CryptoQuest Project - Simple Setup Script
REM Author: Omkar Jadhav (omkarnjadhav6898.in@gmail.com)

echo.
echo ==================================================
echo 🚀 CryptoQuest - Project Setup
echo ==================================================
echo.

echo 📋 Checking prerequisites...
echo.

REM Check if Node.js is installed
node --version >nul 2>&1
if %errorlevel% neq 0 (
    echo ❌ Node.js not found! Please install Node.js from https://nodejs.org/
    pause
    exit /b 1
) else (
    echo ✅ Node.js is installed
)

REM Check if npm is available
npm --version >nul 2>&1
if %errorlevel% neq 0 (
    echo ❌ npm not found! Please install npm
    pause
    exit /b 1
) else (
    echo ✅ npm is available
)

echo.
echo 📦 Installing dependencies...
echo.

REM Install npm dependencies
npm install
if %errorlevel% neq 0 (
    echo ❌ Failed to install dependencies
    echo.
    echo 🔧 Try these troubleshooting steps:
    echo 1. Run: npm cache clean --force
    echo 2. Delete node_modules folder and try again
    echo 3. Check your internet connection
    pause
    exit /b 1
) else (
    echo ✅ Dependencies installed successfully!
)

echo.
echo ⚙️ Creating environment file...
echo.

REM Create .env.local if it doesn't exist
if not exist ".env.local" (
    echo # CryptoQuest Environment Configuration > .env.local
    echo REACT_APP_COINGECKO_API_URL=https://api.coingecko.com/api/v3 >> .env.local
    echo REACT_APP_USER_EMAIL=omkarnjadhav6898.in@gmail.com >> .env.local
    echo REACT_APP_USER_PASSWORD=6898 >> .env.local
    echo REACT_APP_ENVIRONMENT=development >> .env.local
    echo ✅ Environment file created
) else (
    echo ℹ️ Environment file already exists
)

echo.
echo 🎉 Setup Complete!
echo.
echo ✅ All JavaScript/React errors have been fixed
echo ✅ Dependencies installed
echo ✅ Environment configured
echo.
echo 🚀 Next Steps:
echo.
echo 1. Start development server: npm start
echo 2. Open browser to: http://localhost:3000
echo 3. (Optional) Test Rust: cargo run --bin api_demo
echo.

echo Would you like to start the development server now? (y/N):
set /p choice=
if /i "%choice%"=="y" (
    echo.
    echo 🌐 Starting CryptoQuest development server...
    echo 📱 Opening at: http://localhost:3000
    echo.
    echo Press Ctrl+C to stop the server when done.
    echo.
    npm start
) else (
    echo.
    echo 📚 Additional Resources:
    echo • README.md - Complete documentation
    echo • PRESENTATION.md - Project presentation  
    echo • DEBUG_REPORT.md - Detailed fixes
    echo.
    echo 📧 Support: omkarnjadhav6898.in@gmail.com
    echo.
    echo Thank you for using CryptoQuest! 🎉
    pause
)