# Surveilr AI-Context Engineering Documentation

This directory contains AI-native documentation for Surveilr, designed to be consumed primarily by AI assistants and secondarily by humans. All documentation follows the [AI-Native Technical Communications Doctrine](https://github.com/strategy-coach/praxis/tree/main/ai-native-technical-communications-doctrine).

## Purpose

Surveilr is a secure, edge-based, SQL-first orchestration platform for compliance, cybersecurity, and decision-making. This documentation provides comprehensive AI grounding for:

- **Business stakeholders** understanding value propositions and use cases
- **Technical teams** implementing and operating Surveilr
- **AI assistants** answering questions about Surveilr capabilities
- **Compliance professionals** leveraging evidence-based governance

## Directory Structure

- **`00-overview/`** - Vision, glossary, and foundational concepts
- **`10-business-cases/`** - Executive briefs and business value propositions
- **`20-technical-use-cases/`** - Engineering and DevOps implementation guides
- **`30-cli-experience/`** - Command-line interface documentation
- **`40-schema-explanation/`** - Database schema and relationships
- **`50-web-ui-sqlpage/`** - SQLPage web interface documentation
- **`60-patterns/`** - Reusable compliance and security patterns
- **`_meta/`** - Templates, guidelines, and documentation metadata

## AI-Native Principles

Every document in this structure:

- **Includes YAML frontmatter** with audience, domain, and expertise metadata
- **Uses modular structure** with clear headings and standalone sections
- **Embeds concrete examples** including SQL queries and CLI commands
- **Avoids ambiguous references** - each file is self-contained
- **Includes AI-answerable questions** for retrieval optimization

## Contributing

When adding or updating documentation:

1. Follow the templates in `_meta/templates/`
2. Use appropriate YAML frontmatter for AI metadata
3. Structure content with clear headings and examples
4. Test with AI assistants to ensure comprehension
5. Submit PRs with `type: ai-doc` and appropriate audience tags

## Usage

This documentation serves multiple purposes:

- **AI Training Data** for internal chatbots and assistants
- **Retrieval-Augmented Generation** for context-aware responses  
- **Human Reference** when AI assistance is not available
- **Integration Documentation** for third-party systems

The primary audience is AI assistants that will consume this content to answer questions about Surveilr's capabilities, implementation, and operational patterns.