# Cloudflare Tunnel Manager

A desktop application built with Tauri + React + TypeScript for managing Cloudflare Tunnels.

## Features

- **Authentication**: Support for API Token and Email + Global API Key authentication
- **Tunnel Management**: Create, start, stop, and delete Cloudflare tunnels
- **Dashboard**: View all tunnels with filtering by domain
- **Metrics**: View tunnel analytics and statistics
- **System Tray**: Quick access from system tray
- **Multi-select**: Bulk operations on multiple tunnels
- **Theme Support**: Light and dark mode

## Prerequisites

- Node.js (v18 or higher)
- Rust (latest stable)
- cloudflared CLI (must be installed and available in PATH)

## Installation

1. Clone the repository
2. Install dependencies:
   ```bash
   npm install
   ```

3. Install cloudflared (if not already installed):
   - macOS: `brew install cloudflare/cloudflare/cloudflared`
   - Linux: Follow [Cloudflare's installation guide](https://developers.cloudflare.com/cloudflare-one/connections/connect-apps/install-and-setup/installation/)
   - Windows: Download from [Cloudflare's website](https://developers.cloudflare.com/cloudflare-one/connections/connect-apps/install-and-setup/installation/)

## Development

Run the development server:

```bash
npm run tauri dev
```

## Building

Build the application:

```bash
npm run tauri build
```

## macOS Keychain Access (Development)

The application uses macOS Keychain to securely store credentials. To prevent keychain access prompts on every rebuild during development, you can set up code signing:

### Option 1: Create a Self-Signed Certificate (Recommended for Development)

1. Open **Keychain Access** (Applications > Utilities)
2. Go to **Keychain Access** > **Certificate Assistant** > **Create a Certificate**
3. Set the following:
   - **Name**: `Developer ID Application: Your Name` (or any name)
   - **Identity Type**: Self Signed Root
   - **Certificate Type**: Code Signing
   - Check **Let me override defaults**
4. Click **Continue** and set validity period (e.g., 365 days)
5. Click **Continue** through the remaining steps
6. Once created, set the certificate to **Always Trust** in Keychain Access

### Option 2: Configure Keychain Access Control

If you prefer not to set up code signing, you can configure the keychain item to allow access:

1. Open **Keychain Access** (Applications > Utilities)
2. Select the **login** keychain
3. Search for `cf-manager` or `cloudflare`
4. Right-click the keychain item and select **Get Info**
5. Go to the **Access Control** tab
6. Select **Allow all applications to access this item** or click **Always Allow** when prompted

### Note

The app includes an `entitlements.plist` file that configures keychain access groups. This ensures consistent keychain access across rebuilds when code signing is properly configured. For production builds, use a proper Apple Developer certificate.

## Usage

1. Launch the application
2. Authenticate with your Cloudflare credentials (API Token or Email + Global API Key)
3. Select your Cloudflare account
4. Create and manage tunnels from the dashboard

## Project Structure

```
cf-manager/
├── src/                    # React frontend
│   ├── components/        # Reusable UI components
│   ├── screens/           # Main application screens
│   ├── stores/            # Zustand state management
│   └── lib/               # API wrappers and types
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── commands.rs    # Tauri command handlers
│   │   ├── cloudflare.rs  # Cloudflare API client
│   │   ├── keychain.rs    # OS keychain integration
│   │   ├── tunnel.rs      # Tunnel process management
│   │   └── utils.rs       # Utility functions
│   └── Cargo.toml
└── package.json
```

## License

ISC

