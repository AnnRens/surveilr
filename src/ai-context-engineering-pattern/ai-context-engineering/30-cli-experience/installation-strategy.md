---
title: "surveilr Installation & Upkeep Strategy"
version: "1.0.0"
date: "2025-08-19"
author: "surveilr Development Team"
status: "Draft"
category: "Technical Strategy"
tags:
  - installation
  - deployment
  - maintenance
  - devops
  - security
target_audience:
  - "DevOps Engineers"
  - "Enterprise IT"
  - "Software Developers"
  - "System Administrators"
review_cycle: "Monthly"
next_review: "2025-09-19"
dependencies:
  - "surveilr core binary"
  - "surveilrctl controller"
  - "Release pipeline"
  - "Package repositories"
related_docs:
  - "Security Policy"
  - "Developer Guide"
  - "Enterprise Deployment Guide"
approval_required: true
---

# surveilr Installation & Upkeep Strategy

## Executive Summary

This document defines the comprehensive installation and maintenance strategy for `surveilr` (Resource Surveillance & Integration Engine) and `surveilrctl` (lightweight controller agent). The strategy ensures zero-friction installation across all major platforms while maintaining security, reliability, and enterprise compliance.

## Core Architecture

### surveilr
- **Purpose**: SQL-centric evidence warehouse
- **Design**: Single binary, dependency-free
- **Distribution**: Standalone executable
- **Size**: <50MB optimized binary

### surveilrctl  
- **Purpose**: Controller for optional dependencies
- **Repository**: https://github.com/surveilr/surveilrctl
- **Function**: Manages osquery and other optional components
- **Architecture**: Lightweight agent with lifecycle management

## 1. Installation Matrix

### Package Managers

| Platform | surveilr Command | surveilrctl Command |
|----------|------------------|---------------------|
| **Homebrew** | `brew install surveilr/tap/surveilr` | `brew install surveilr/tap/surveilrctl` |
| **Scoop** | `scoop bucket add surveilr https://github.com/surveilr/scoop-bucket`<br>`scoop install surveilr` | `scoop install surveilrctl` |
| **Winget** | `winget install surveilr.surveilr` | `winget install surveilr.surveilrctl` |
| **Snap** | `snap install surveilr` | `snap install surveilrctl` |
| **Go** | `go install github.com/surveilr/surveilr@latest` | `go install github.com/surveilr/surveilrctl@latest` |
| **Mise** | `mise install surveilr@latest` | `mise install surveilrctl@latest` |
| **eget** | `eget surveilr/surveilr` | `eget surveilr/surveilrctl` |

### Linux Package Repositories

| Distribution | surveilr Command | surveilrctl Command |
|--------------|------------------|---------------------|
| **Debian/Ubuntu** | `curl -fsSL https://repo.surveilr.com/debian/setup.sh \| sudo sh`<br>`sudo apt install surveilr` | `sudo apt install surveilrctl` |
| **RHEL/CentOS/Fedora** | `curl -fsSL https://repo.surveilr.com/rpm/setup.sh \| sudo sh`<br>`sudo dnf install surveilr` | `sudo dnf install surveilrctl` |
| **Alpine** | `echo "https://repo.surveilr.com/alpine/main" >> /etc/apk/repositories`<br>`apk add surveilr` | `apk add surveilrctl` |
| **Arch** | `yay -S surveilr` | `yay -S surveilrctl` |

### Developer Dependencies

| Ecosystem | surveilr Integration | surveilrctl Integration |
|-----------|---------------------|------------------------|
| **Ruby** | `gem 'surveilr'` | `gem 'surveilrctl'` |
| **Node.js** | `npm install @surveilr/surveilr` | `npm install @surveilr/surveilrctl` |
| **Swift** | `.package(url: "https://github.com/surveilr/swift-surveilr", from: "1.0.0")` | `.package(url: "https://github.com/surveilr/swift-surveilrctl", from: "1.0.0")` |
| **Python** | `pip install surveilr` | `pip install surveilrctl` |

### Manual Installation

#### Universal Install Script
```bash
# Install surveilr
curl -fsSL https://get.surveilr.com | sh

# Install surveilrctl  
curl -fsSL https://get.surveilr.com/ctl | sh

# With options
curl -fsSL https://get.surveilr.com | sh -s -- \
  --prefix=/usr/local/bin \
  --channel=stable \
  --version=1.2.3
```

#### Direct Binary Download
```bash
# Linux/macOS
wget https://releases.surveilr.com/v1.2.3/surveilr-$(uname -s)-$(uname -m) -O surveilr
chmod +x surveilr

# Windows PowerShell
Invoke-WebRequest -Uri "https://releases.surveilr.com/v1.2.3/surveilr-windows-amd64.exe" -OutFile "surveilr.exe"
```

## 2. Maintenance Strategy

### Update Channels

| Channel | Purpose | Update Frequency | Stability |
|---------|---------|------------------|-----------|
| **edge** | Latest builds | Every commit | Unstable |
| **beta** | Pre-release testing | Weekly | Testing |
| **stable** | Production ready | Monthly | Stable |
| **lts** | Long-term support | Quarterly | Maximum stability |

### Self-Update Mechanism

#### surveilr Self-Update
```bash
# Update to latest stable
surveilr self update

# Update to specific channel
surveilr self update --channel=beta

# Update to specific version
surveilr self update --version=1.2.3

# Check for updates without installing
surveilr self update --check

# Update with backup
surveilr self update --backup
```

#### surveilrctl Self-Update
```bash
# Update controller
surveilrctl self update

# Update with managed dependencies
surveilrctl self update --update-deps

# Rollback to previous version
surveilrctl self rollback
```

### Dependency Management via surveilrctl

#### Optional Dependency Lifecycle
```bash
# Install osquery
surveilrctl deps install osquery

# Install specific version
surveilrctl deps install osquery@5.8.2

# List available dependencies
surveilrctl deps list --available

# Show installed dependencies
surveilrctl deps list --installed

# Update all dependencies
surveilrctl deps update

# Remove dependency
surveilrctl deps remove osquery

# Check dependency health
surveilrctl deps doctor
```

### Health Checking

#### surveilr doctor
```bash
surveilr doctor
# ✅ Binary integrity: OK
# ✅ SQL engine: OK  
# ✅ File permissions: OK
# ✅ Configuration: OK
# ⚠️  Optional dependency 'osquery' not found (install via surveilrctl)
```

#### surveilrctl doctor
```bash
surveilrctl doctor
# ✅ Controller status: OK
# ✅ osquery: v5.8.2 (healthy)
# ✅ Managed services: 2 running
# ⚠️  Update available: osquery v5.9.0
# ❌ Permission issue: /var/log/surveilr (fix with --repair)

# Auto-repair issues
surveilrctl doctor --repair
```

## 3. Developer Experience

### Ruby Integration
```ruby
# Gemfile
gem 'surveilr', '~> 1.2'

# Usage
require 'surveilr'
Surveilr.version
# => "1.2.3"

# Binary location override
ENV['SURVEILR_BIN'] = '/custom/path/surveilr'
```

### Node.js Integration
```javascript
// package.json
{
  "dependencies": {
    "@surveilr/surveilr": "^1.2.0"
  }
}

// Usage
const surveilr = require('@surveilr/surveilr');
console.log(surveilr.version);

// CI override
process.env.SURVEILR_BIN = '/ci/cache/surveilr';
```

### Swift Integration
```swift
// Package.swift
dependencies: [
    .package(url: "https://github.com/surveilr/swift-surveilr", from: "1.0.0")
]

// Usage
import Surveilr

let version = Surveilr.version()
print("surveilr version: \(version)")

// Override binary path
Surveilr.binaryPath = "/custom/surveilr"
```

### CI Environment Variables
```bash
# Override binary locations
export SURVEILR_BIN=/opt/surveilr/bin/surveilr
export SURVEILRCTL_BIN=/opt/surveilr/bin/surveilrctl

# Disable auto-updates in CI
export SURVEILR_NO_AUTO_UPDATE=1

# Use specific channel
export SURVEILR_CHANNEL=stable
```

### Quick Start Examples

#### Ruby Hello World
```ruby
# Gemfile
gem 'surveilr'

# hello.rb
require 'surveilr'
puts Surveilr.execute("SELECT 'Hello from surveilr!' as message")
```

#### Node.js Hello World
```javascript
// package.json
{ "dependencies": { "@surveilr/surveilr": "latest" } }

// hello.js
const surveilr = require('@surveilr/surveilr');
surveilr.query("SELECT 'Hello from surveilr!' as message")
  .then(console.log);
```

#### Swift Hello World
```swift
import Surveilr

let result = try Surveilr.query("SELECT 'Hello from surveilr!' as message")
print(result)
```

## 4. Ops Experience

### Enterprise Repository Setup

#### Debian Repository
```bash
# Setup script
curl -fsSL https://repo.surveilr.com/debian/setup.sh | sudo sh

# Manual setup
wget -qO - https://repo.surveilr.com/debian/key.asc | sudo apt-key add -
echo "deb https://repo.surveilr.com/debian stable main" | sudo tee /etc/apt/sources.list.d/surveilr.list
sudo apt update
```

#### RPM Repository
```bash
# Setup script  
curl -fsSL https://repo.surveilr.com/rpm/setup.sh | sudo sh

# Manual setup
sudo tee /etc/yum.repos.d/surveilr.repo <<EOF
[surveilr]
name=surveilr Repository
baseurl=https://repo.surveilr.com/rpm/stable/\$basearch
enabled=1
gpgcheck=1
gpgkey=https://repo.surveilr.com/rpm/key.asc
EOF
```

### Homebrew Tap
```ruby
# surveilr/homebrew-tap/surveilr.rb
class Surveilr < Formula
  desc "Resource Surveillance & Integration Engine"
  homepage "https://surveilr.com"
  version "1.2.3"
  
  if OS.mac?
    if Hardware::CPU.arm?
      url "https://releases.surveilr.com/v1.2.3/surveilr-darwin-arm64"
      sha256 "abc123..."
    else
      url "https://releases.surveilr.com/v1.2.3/surveilr-darwin-amd64"  
      sha256 "def456..."
    end
  elsif OS.linux?
    url "https://releases.surveilr.com/v1.2.3/surveilr-linux-amd64"
    sha256 "ghi789..."
  end

  def install
    bin.install "surveilr-#{OS.kernel_name.downcase}-#{Hardware::CPU.arch}" => "surveilr"
  end
end
```

### Scoop Manifest
```json
{
  "version": "1.2.3",
  "description": "Resource Surveillance & Integration Engine",
  "homepage": "https://surveilr.com",
  "license": "Apache-2.0",
  "architecture": {
    "64bit": {
      "url": "https://releases.surveilr.com/v1.2.3/surveilr-windows-amd64.exe",
      "hash": "sha256:abc123...",
      "bin": [["surveilr-windows-amd64.exe", "surveilr"]]
    }
  },
  "checkver": {
    "github": "https://github.com/surveilr/surveilr"
  },
  "autoupdate": {
    "architecture": {
      "64bit": {
        "url": "https://releases.surveilr.com/v$version/surveilr-windows-amd64.exe"
      }
    }
  }
}
```

### Service Management with surveilrctl

#### superveilrctl as System Service
```bash
# Install as systemd service
surveilrctl service install --user=surveilr --config=/etc/surveilr/config.yaml

# Start service
surveilrctl service start

# Check status
surveilrctl service status

# View logs
surveilrctl service logs --tail=100

# Restart managed dependencies
surveilrctl service restart osquery
```

#### Configuration Management
```yaml
# /etc/surveilr/surveilrctl.yaml
dependencies:
  osquery:
    version: "5.8.2"
    config_path: "/etc/osquery/osquery.conf"
    flags:
      - "--verbose"
      - "--config_refresh=60"
  
update:
  channel: "stable"
  check_interval: "24h"
  auto_update: false

logging:
  level: "info"
  file: "/var/log/surveilr/surveilrctl.log"
  max_size: "100MB"
  max_files: 5
```

## 5. Security & Compliance

### Code Signing Strategy

#### Binary Signatures
- **GPG signatures** for all release artifacts
- **Apple codesigning** for macOS binaries  
- **Windows Authenticode** for Windows executables
- **Sigstore cosign** for container images

#### Signature Verification
```bash
# Verify GPG signature
gpg --verify surveilr-1.2.3.sig surveilr-1.2.3

# Verify with cosign
cosign verify --key=https://repo.surveilr.com/cosign.pub surveilr:1.2.3

# Built-in verification
surveilr --verify-signature
```

### Software Bill of Materials (SBOM)

#### SBOM Generation
- **SPDX format** for all releases
- **CycloneDX format** for container compatibility
- **Dependency tracking** for both direct and transitive deps
- **License compliance** reporting

#### SBOM Access
```bash
# Download SBOM
curl -O https://releases.surveilr.com/v1.2.3/surveilr-1.2.3.spdx.json

# View embedded SBOM
surveilr sbom --format=spdx

# Security scan results
surveilr sbom --security-report
```

### Provenance & Reproducibility

#### Build Provenance
- **SLSA Level 3** compliance
- **GitHub Actions** attestations
- **Build environment** documentation
- **Source code** linking

#### Reproducible Builds
```bash
# Verify reproducible build
surveilr --verify-build --expected-hash=sha256:abc123...

# Build locally with same environment
docker run --rm -v $(pwd):/workspace surveilr/builder:1.2.3 make build

# Compare checksums
sha256sum surveilr-local surveilr-release
```

### Air-Gapped Installation

#### Offline Bundle Creation
```bash
# Create offline installer
surveilr bundle create \
  --channel=stable \
  --version=1.2.3 \
  --include-deps=osquery \
  --output=surveilr-offline-1.2.3.tar.gz

# Verify bundle integrity
surveilr bundle verify surveilr-offline-1.2.3.tar.gz
```

#### Air-Gapped Installation
```bash
# Extract and install offline bundle
tar -xzf surveilr-offline-1.2.3.tar.gz
cd surveilr-offline-1.2.3
./install.sh --offline --prefix=/opt/surveilr

# Verify installation
/opt/surveilr/bin/surveilr --version
/opt/surveilr/bin/surveilrctl doctor --offline
```

### Security Policies

#### Enterprise Security Controls
- **Binary allow-listing** support
- **Network policy** compliance
- **Audit logging** for all operations
- **Role-based access** control

#### Compliance Certifications
- **SOC 2 Type II** compliance
- **FedRAMP** ready artifacts
- **ISO 27001** process alignment
- **NIST** framework mapping

## 6. Rollout Plan & Phases

### Phase 1: Foundation (Weeks 1-2)
**Deliverables:**
- [ ] Release artifact pipeline with signatures
- [ ] SBOM generation for both binaries
- [ ] `self update` implementation
- [ ] `doctor` command implementation
- [ ] Basic provenance tracking

**Success Criteria:**
- Signed binaries available at releases.surveilr.com
- Self-update works across all platforms
- Doctor command identifies common issues

### Phase 2: Package Managers (Weeks 3-4)  
**Deliverables:**
- [ ] Homebrew tap with auto-update
- [ ] Scoop bucket and manifests
- [ ] Winget package submission
- [ ] eget compatibility testing
- [ ] Universal install script (get.surveilr.com)

**Success Criteria:**
- `brew install surveilr/tap/surveilr` works
- Windows users can install via Scoop/Winget
- `curl | sh` installer supports all flags

### Phase 3: Linux Repositories (Weeks 5-6)
**Deliverables:**
- [ ] Debian/Ubuntu repository
- [ ] RPM repository (RHEL/CentOS/Fedora)  
- [ ] Alpine Linux packages
- [ ] Arch Linux AUR packages
- [ ] Repository automation and signing

**Success Criteria:**
- `apt install surveilr` works on Ubuntu
- `dnf install surveilr` works on Fedora  
- All packages pass distribution policy checks

### Phase 4: Developer SDKs (Week 7)
**Deliverables:**
- [ ] Ruby gem with binary shim
- [ ] Node.js npm package with binary shim
- [ ] Swift package with binary integration
- [ ] Python pip package (optional)
- [ ] CI environment variable support

**Success Criteria:**
- Ruby developers can `gem install surveilr`
- Node.js developers can `npm install @surveilr/surveilr`  
- Swift Package Manager integration works
- CI overrides function properly

### Phase 5: Advanced Features (Week 8)
**Deliverables:**
- [ ] Snap package publication
- [ ] Mise plugin implementation
- [ ] `surveilrctl deps install` functionality
- [ ] Air-gapped installer bundles
- [ ] Enterprise repository documentation

**Success Criteria:**
- `snap install surveilr` works
- `surveilrctl` can manage osquery lifecycle
- Air-gapped installation tested in isolated environment
- Enterprise customers can deploy at scale

### Success Metrics

#### Installation Success Rate
- **Target**: >95% successful installations across all methods
- **Measurement**: Automated testing on clean VMs
- **Reporting**: Weekly dashboard with breakdowns by platform

#### Time to Working Installation
- **Target**: <60 seconds from command to `surveilr --version`
- **Measurement**: CI pipeline timing across platforms
- **Reporting**: P95 installation times by method

#### Update Reliability
- **Target**: >99% successful updates with rollback capability
- **Measurement**: Automated update testing across versions
- **Reporting**: Update success rates by channel and platform

#### Developer Experience
- **Target**: 5-minute "hello world" for each language SDK
- **Measurement**: Documentation walkthrough testing
- **Reporting**: Developer onboarding funnel analysis

## Documentation Strategy

### Installation Documentation Structure
```
docs/
├── installation/
│   ├── index.md (unified install page with tabs)
│   ├── package-managers.md
│   ├── developer-dependencies.md
│   ├── manual-installation.md
│   └── enterprise.md
├── maintenance/
│   ├── updates.md
│   ├── dependency-management.md  
│   └── troubleshooting.md
└── security/
    ├── signatures.md
    ├── sbom.md
    └── air-gapped.md
```

### Quick Start Cards
Each installation method gets a quick start card with:
- One-line install command
- Verification step (`surveilr --version`)
- Basic usage example
- Link to detailed documentation

## Monitoring & Analytics

### Installation Telemetry
- **Opt-in telemetry** for installation success/failure
- **Platform distribution** analytics
- **Channel adoption** tracking
- **Error categorization** and alerting

### Update Analytics  
- **Update adoption rates** by channel
- **Rollback frequency** and reasons
- **Dependency health** across managed installs
- **Performance impact** of updates

## Conclusion

This strategy provides a comprehensive approach to zero-friction installation and maintenance for surveilr and surveilrctl. By implementing these phases systematically, we ensure that users can install and maintain both tools reliably across all supported platforms while maintaining enterprise-grade security and compliance standards.

The key success factors are:
1. **Consistency** across all installation methods  
2. **Reliability** of updates and health checking
3. **Security** through signing and provenance
4. **Simplicity** for developers and operators
5. **Enterprise readiness** for large-scale deployments

Regular review and iteration of this strategy will ensure it continues to meet evolving user needs and platform requirements.