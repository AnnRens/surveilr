# Resource Surveillance System Overview

<p align="center">
  <img src="support/surveilr-logo-with-text-264x66px.png" width="264" height="66"/>
</p>

## Introduction

Resource Surveillance (`surveilr`) is a comprehensive system for monitoring, collecting, and analyzing resources across diverse environments. It has evolved from a simple file system inspector into a powerful surveillance platform capable of ingesting data from multiple sources, processing it, and providing SQL-based interfaces for analysis.

This document provides a technical overview of the system architecture, components, and their relationships.

## System Architecture

The Resource Surveillance system follows a modular, layered architecture:

1. **Foundation Layer** - Core utilities and abstractions
2. **Resource Layer** - Resource handling and classification
3. **Business Logic Layer** - Data processing and persistence
4. **Specialized Integration Modules** - Domain-specific connectors
5. **Interface Layers** - User and external system interfaces

## Core Components

### Common Module (`common`)

The foundation layer providing core utilities used throughout the system:

- Device identification and system information management
- SQLite extensions and helper functions
- Version tracking for internal dependencies
- Cross-platform support for core functionality

### Resource Module (`resource`)

Provides abstractions for resource handling:

- Uniform resource identification and classification
- Content extraction and metadata handling
- Resource flags and path rules
- File system path handling and attribute extraction
- Support for executable resources

### Resource Serialization Module (`resource_serde`)

The main data processing engine:

- Serialization/deserialization of resources
- Database persistence operations
- Ingest workflows for different data sources
- Command processing and shell execution
- Integration with external storage via OpenDAL
- Data deidentification framework

## Specialized Data Connectors

### Email Integration (`resource_imap`)

Handles email resource processing:

- IMAP protocol implementation
- Microsoft 365 OAuth authentication
- Email content and attachment extraction
- Multiple authentication methods
- Email search and filtering

### PLM Integration (`resource_plm`)

Integrates with Product Lifecycle Management systems:

- Support for multiple platforms (GitHub, GitLab, Jira, OpenProject)
- Issue, comment, and project metadata extraction
- Normalization of data across different PLM systems
- Attachment and reaction handling

## Interface and Server Components

### PostgreSQL Interface (`udi_pgp`)

Provides SQL access through PostgreSQL wire protocol:

- SQL query processing and execution
- PostgreSQL-compatible interface
- Session management and remote execution
- Configuration via Nickel language
- Health monitoring

### Osquery Integration (`udi_pgp_osquery`)

Extends the SQL interface with system information queries:

- osquery integration for system data
- Local and remote execution support
- Query schema handling
- Result transformation to SQL format

### Management Server (`surveilr_osquery_ms`)

Implements a centralized management server for osquery:

- Node enrollment and configuration
- Query scheduling and distribution
- Log processing with filtering
- Secure TLS communication
- Web UI for visualization

### Command-Line Interface (`surveilr_ux_cli`)

Main application entry point:

- Command-line argument parsing
- Routing to appropriate handlers
- Integration point for all modules
- Self-update mechanism
- Web UI launching capability

## Support Components

### JavaScript Runtime (`surveilr_deno_core`)

Provides JavaScript/TypeScript execution:

- Script execution environment
- Async script support
- Command-line interface for scripts

### Documentation Generators

- `generate_docs_macro_derive`: Documentation generation macro
- `surveilr_extensions_docs_macro`: Extension documentation processor

## Data Flow

1. Resources are identified and collected from various sources (file system, emails, PLM systems)
2. Resources are processed, classified, and enriched with metadata
3. Processed resources are stored in SQLite databases (RSSDs)
4. RSSDs can be queried through SQL interfaces (direct SQLite or PostgreSQL wire protocol)
5. Management server distributes queries to nodes and collects results
6. Results can be visualized through the web UI or processed further with SQL

## Key Features

- Extensible resource surveillance framework
- SQL-based analysis capabilities
- Support for multiple data sources
- Secure remote execution
- Centralized management
- Data deidentification
- Web-based visualization

## Use Cases

1. **System Monitoring**: Track system resources and changes
2. **Data Integration**: Collect and normalize data from diverse sources
3. **Security Analysis**: Monitor system security and detect anomalies
4. **Compliance Checks**: Verify system configurations against compliance requirements
5. **Resource Inventory**: Maintain detailed inventory of system resources
6. **Email Analysis**: Extract and analyze email content in structured format
7. **Project Management Integration**: Connect with PLM systems for unified analysis