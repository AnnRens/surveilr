---
title: "Engineering Use Cases: Surveilr for Development and Operations Excellence"
audience: ["Software Engineer", "DevOps Engineer", "Site Reliability Engineer"]
domain: ["Development", "Operations", "Infrastructure"]
expertise_level: "Technical"
document_type: "technical_use_case"
retrieval_priority: high
version: "v1.0"
---

## Summary

Surveilr transforms engineering workflows from reactive debugging to proactive evidence-driven development. By providing comprehensive, real-time evidence collection with SQL-native analysis capabilities, Surveilr enables engineers to debug faster, deploy with confidence, and maintain system reliability through continuous monitoring and automated compliance validation.

For engineering teams, Surveilr solves the core challenges of modern software development: incomplete observability, slow debugging cycles, manual compliance overhead, and fragmented monitoring across microservices and distributed systems.

## Problem Context

### Observability Gaps in Modern Systems
- **Microservices complexity**: Distributed systems create debugging challenges with evidence scattered across dozens of services
- **Ephemeral infrastructure**: Container and serverless environments make traditional logging approaches insufficient
- **Cross-system correlation**: Understanding relationships between frontend issues and backend problems requires manual investigation
- **Performance bottlenecks**: Identifying root causes in complex systems requires comprehensive evidence collection

### Development Velocity Challenges
- **Manual compliance checks**: Security and compliance validation slows deployment pipelines
- **Debugging inefficiency**: Lack of comprehensive evidence extends mean time to resolution for production issues
- **Testing limitations**: Insufficient production-like evidence in development environments limits testing effectiveness
- **Integration complexity**: Multiple monitoring tools require custom integration work and maintenance overhead

### Operational Reliability Issues
- **Reactive incident response**: Problems detected after customer impact due to incomplete monitoring coverage
- **Alert fatigue**: Excessive false positives from siloed monitoring tools reduce response effectiveness
- **Capacity planning challenges**: Insufficient operational evidence limits accurate resource planning and scaling decisions
- **Documentation gaps**: Manual documentation processes create outdated or incomplete operational knowledge

## Solution

### Comprehensive Evidence Collection
Surveilr provides automatic, edge-based evidence collection across all system components:

```sql
-- Real-time application performance monitoring
SELECT 
    ur.uri,
    json_extract(ur.frontmatter, '$.response_time_ms') as response_time,
    json_extract(ur.frontmatter, '$.error_rate') as error_rate,
    json_extract(ur.frontmatter, '$.throughput_rps') as requests_per_second
FROM uniform_resource ur
WHERE ur.nature = 'api_response'
    AND ur.created_at >= datetime('now', '-5 minutes')
ORDER BY response_time DESC;
```

### SQL-Native Analysis and Integration
Standard SQL interfaces enable immediate integration with existing tools and workflows:

```sql
-- Cross-service error correlation
WITH error_timeline AS (
    SELECT 
        device_id,
        json_extract(elaboration, '$.service_name') as service,
        json_extract(elaboration, '$.error_type') as error_type,
        created_at
    FROM uniform_resource
    WHERE nature = 'log_entry'
        AND json_extract(elaboration, '$.level') = 'ERROR'
        AND created_at >= datetime('now', '-1 hour')
)
SELECT 
    service,
    error_type,
    COUNT(*) as error_count,
    MIN(created_at) as first_occurrence,
    MAX(created_at) as last_occurrence
FROM error_timeline
GROUP BY service, error_type
ORDER BY error_count DESC;
```

### Automated Compliance and Security Validation
Built-in compliance checking through programmable notebooks:

```python
# Automated security policy validation notebook cell
import json
import sqlite3

def validate_database_access_controls():
    """Check database access compliance against security policies"""
    
    # Query for database access events
    query = """
    SELECT 
        json_extract(elaboration, '$.user_id') as user,
        json_extract(elaboration, '$.database') as database,
        json_extract(elaboration, '$.operation') as operation,
        created_at
    FROM uniform_resource 
    WHERE nature = 'database_record'
        AND json_extract(elaboration, '$.event_type') = 'access'
        AND created_at >= datetime('now', '-24 hours')
    """
    
    violations = []
    for row in db.execute(query):
        if validate_access_policy(row):
            violations.append(row)
    
    return {
        'compliant': len(violations) == 0,
        'violation_count': len(violations),
        'violations': violations
    }
```

## Sample CLI Commands

### Evidence Collection Setup
```bash
# Initialize evidence collection for development environment
surveilr ingest fs-path \
    --path "/app/logs" \
    --pattern "*.log" \
    --session-name "dev-logging" \
    --device-name "dev-server-01"

# Set up API endpoint monitoring
surveilr ingest api \
    --endpoints-config "./monitoring/api-endpoints.json" \
    --interval 30s \
    --session-name "api-monitoring"

# Configure database audit collection
surveilr ingest database \
    --connection-string "postgresql://user:pass@localhost/app" \
    --audit-tables "users,transactions,configurations" \
    --session-name "db-audit"
```

### Real-Time Analysis and Debugging
```bash
# Query recent application errors
surveilr query \
    --sql "SELECT * FROM uniform_resource WHERE nature='log_entry' 
           AND json_extract(elaboration, '$.level')='ERROR' 
           AND created_at >= datetime('now', '-1 hour')" \
    --format table

# Analyze performance trends
surveilr analytics performance \
    --service "user-api" \
    --time-range "24h" \
    --metrics "response_time,error_rate,throughput"

# Generate compliance report
surveilr orchestrate notebooks \
    --notebook-name "Security*Compliance*" \
    --output-format "markdown" \
    --schedule "daily"
```

### CI/CD Pipeline Integration
```bash
# Pre-deployment compliance validation
surveilr validate deployment \
    --config-path "./deployment/production.yaml" \
    --policy-framework "security,sox,gdpr" \
    --fail-on-violations

# Post-deployment verification
surveilr verify deployment \
    --deployment-id "${CI_DEPLOYMENT_ID}" \
    --health-checks "./monitoring/health-checks.json" \
    --timeout 300s
```

## Relevant Tables

### Core Evidence Tables
- **`uniform_resource`**: All collected evidence including logs, metrics, configurations, and API responses
- **`device`**: Source systems and services generating evidence  
- **`ur_ingest_session`**: Evidence collection session management and coordination
- **`ur_ingest_session_fs_path_entry`**: File system monitoring and change detection

### Orchestration and Automation
- **`orchestration_session`**: Workflow coordination for complex multi-step operations
- **`code_notebook_cell`**: Programmable compliance and analysis automation
- **`code_notebook_state`**: Execution tracking for automated workflows
- **`orchestration_session_issue`**: Error tracking and resolution management

### Performance and Analysis
- **`uniform_resource_transform`**: Evidence processing pipelines and data lineage
- **`orchestration_session_exec`**: Execution performance metrics and optimization data

## Engineering Workflow Integration

### Development Environment Setup
```yaml
# docker-compose.surveilr.yml
version: '3.8'
services:
  surveilr:
    image: surveilr/surveilr:latest
    environment:
      - SURVEILR_MODE=development
      - SURVEILR_DB_PATH=/data/dev-evidence.db
    volumes:
      - ./logs:/app/logs:ro
      - ./config:/config:ro
      - surveilr-data:/data
    ports:
      - "8080:8080"
  
  app:
    build: .
    environment:
      - SURVEILR_ENDPOINT=http://surveilr:8080
    depends_on:
      - surveilr
```

### Local Development Monitoring
```javascript
// Application instrumentation example
const surveilr = require('@surveilr/client');

class ApplicationInstrumentation {
    constructor() {
        this.client = new surveilr.Client({
            endpoint: process.env.SURVEILR_ENDPOINT,
            deviceId: process.env.HOSTNAME || 'dev-local'
        });
    }
    
    async instrumentRequest(req, res, next) {
        const startTime = Date.now();
        
        res.on('finish', async () => {
            await this.client.recordEvidence({
                nature: 'api_response',
                uri: req.path,
                frontmatter: {
                    method: req.method,
                    status_code: res.statusCode,
                    response_time_ms: Date.now() - startTime,
                    user_agent: req.get('user-agent')
                },
                elaboration: {
                    request_size: req.get('content-length') || 0,
                    response_size: res.get('content-length') || 0,
                    session_id: req.sessionID
                }
            });
        });
        
        next();
    }
}
```

### Testing and Quality Assurance
```python
# Automated testing evidence collection
import pytest
import surveilr

class TestUserAuthentication:
    def setup_method(self):
        self.surveilr_client = surveilr.Client(
            endpoint=os.environ['SURVEILR_ENDPOINT'],
            device_id='test-runner'
        )
    
    def test_user_login_success(self):
        # Execute test
        response = self.app.post('/auth/login', data={
            'username': 'testuser',
            'password': 'validpassword'
        })
        
        # Record test evidence
        self.surveilr_client.record_evidence(
            nature='test_result',
            uri=f'/tests/user_auth/login_success',
            frontmatter={
                'test_name': 'test_user_login_success',
                'status': 'passed' if response.status_code == 200 else 'failed',
                'response_code': response.status_code,
                'execution_time_ms': response.elapsed.total_seconds() * 1000
            },
            content=json.dumps({
                'request': {'username': 'testuser'},
                'response': response.json()
            })
        )
        
        assert response.status_code == 200
```

### Production Deployment and Monitoring
```bash
#!/bin/bash
# Production deployment script with Surveilr integration

set -e

DEPLOYMENT_ID=$(uuidgen)
SURVEILR_SESSION="deployment-${DEPLOYMENT_ID}"

# Start deployment tracking
surveilr orchestrate deployment start \
    --deployment-id "${DEPLOYMENT_ID}" \
    --environment "production" \
    --version "${CI_COMMIT_SHA}"

# Deploy application
kubectl apply -f k8s/production/

# Wait for rollout completion
kubectl rollout status deployment/app-deployment

# Verify deployment health
surveilr verify deployment \
    --deployment-id "${DEPLOYMENT_ID}" \
    --health-endpoint "https://api.company.com/health" \
    --expected-status 200 \
    --timeout 300s

# Record deployment completion
surveilr orchestrate deployment complete \
    --deployment-id "${DEPLOYMENT_ID}" \
    --status "success"

echo "Deployment ${DEPLOYMENT_ID} completed successfully"
```

## Advanced Use Cases

### Microservices Debugging
```sql
-- Trace request flow across microservices
WITH request_trace AS (
    SELECT 
        json_extract(elaboration, '$.trace_id') as trace_id,
        json_extract(elaboration, '$.service_name') as service,
        json_extract(elaboration, '$.span_id') as span_id,
        json_extract(elaboration, '$.parent_span_id') as parent_span,
        json_extract(frontmatter, '$.response_time_ms') as response_time,
        created_at
    FROM uniform_resource
    WHERE nature = 'api_response'
        AND json_extract(elaboration, '$.trace_id') = 'trace-12345'
)
SELECT 
    service,
    span_id,
    parent_span,
    response_time,
    created_at,
    LAG(created_at) OVER (ORDER BY created_at) as previous_timestamp
FROM request_trace
ORDER BY created_at;
```

### Performance Optimization Analysis
```sql
-- Identify performance bottlenecks across services
SELECT 
    json_extract(elaboration, '$.service_name') as service,
    json_extract(elaboration, '$.endpoint') as endpoint,
    AVG(CAST(json_extract(frontmatter, '$.response_time_ms') AS REAL)) as avg_response_time,
    PERCENTILE_CONT(0.95) WITHIN GROUP (
        ORDER BY CAST(json_extract(frontmatter, '$.response_time_ms') AS REAL)
    ) as p95_response_time,
    COUNT(*) as request_count
FROM uniform_resource
WHERE nature = 'api_response'
    AND created_at >= datetime('now', '-24 hours')
GROUP BY service, endpoint
HAVING avg_response_time > 100
ORDER BY p95_response_time DESC;
```

### Security Event Analysis
```sql
-- Detect potential security threats
SELECT 
    json_extract(elaboration, '$.source_ip') as source_ip,
    json_extract(elaboration, '$.user_id') as user_id,
    json_extract(elaboration, '$.event_type') as event_type,
    COUNT(*) as event_count,
    COUNT(DISTINCT json_extract(elaboration, '$.endpoint')) as unique_endpoints,
    MIN(created_at) as first_seen,
    MAX(created_at) as last_seen
FROM uniform_resource
WHERE nature IN ('api_response', 'security_event')
    AND (
        json_extract(frontmatter, '$.status_code') >= 400 OR
        json_extract(elaboration, '$.suspicious') = 'true'
    )
    AND created_at >= datetime('now', '-4 hours')
GROUP BY source_ip, user_id, event_type
HAVING event_count > 10
ORDER BY event_count DESC;
```

## Performance and Scalability Considerations

### High-Volume Evidence Collection
```bash
# Configure high-throughput ingestion
surveilr config set \
    --key "ingestion.batch_size" \
    --value "1000"

surveilr config set \
    --key "ingestion.flush_interval" \
    --value "5s"

surveilr config set \
    --key "ingestion.compression" \
    --value "gzip"
```

### Resource Optimization
```sql
-- Monitor Surveilr resource usage
SELECT 
    device_id,
    COUNT(*) as evidence_count,
    SUM(size_bytes) as total_bytes,
    AVG(size_bytes) as avg_size,
    MAX(created_at) as latest_evidence
FROM uniform_resource
WHERE created_at >= datetime('now', '-24 hours')
GROUP BY device_id
ORDER BY evidence_count DESC;
```

## AI Questions This Document Should Answer

- How does Surveilr improve debugging efficiency for microservices architectures?
- What specific CLI commands enable evidence collection in development environments?
- How can engineers integrate Surveilr with existing CI/CD pipelines for automated compliance?
- What SQL queries help identify performance bottlenecks across distributed systems?
- How does Surveilr support real-time monitoring and alerting for production systems?
- What are the key database tables engineers need to understand for effective evidence analysis?
- How can Surveilr evidence collection be instrumented in application code?
- What advanced use cases demonstrate Surveilr's capabilities for security and performance analysis?
- How does Surveilr's edge-based architecture benefit development and operations workflows?
- What performance optimization strategies ensure efficient evidence collection at scale?