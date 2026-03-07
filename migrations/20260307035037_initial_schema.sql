CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE tenants (
                         id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                         name VARCHAR(255) NOT NULL,
                         alert_webhook_url VARCHAR(512),
                         alert_email VARCHAR(255),
                         is_active BOOLEAN DEFAULT TRUE,
                         created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE target_companies (
                                  id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                                  tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
                                  corporate_name VARCHAR(255) NOT NULL,
                                  tax_id VARCHAR(20) NOT NULL,
                                  state_registration VARCHAR(50),
                                  is_active BOOLEAN DEFAULT TRUE,
                                  UNIQUE(tenant_id, tax_id)
);

CREATE TABLE compliance_obligations (
                                        id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                                        target_company_id UUID NOT NULL REFERENCES target_companies(id) ON DELETE CASCADE,
                                        obligation_type VARCHAR(50) NOT NULL,
                                        status VARCHAR(50) NOT NULL,
                                        expiration_date DATE,
                                        last_verified_at TIMESTAMP WITH TIME ZONE,
                                        next_verification_due TIMESTAMP WITH TIME ZONE NOT NULL,
                                        raw_evidence_path TEXT
);

CREATE TABLE notification_audit_log (
                                        id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
                                        tenant_id UUID NOT NULL REFERENCES tenants(id),
                                        compliance_obligation_id UUID NOT NULL REFERENCES compliance_obligations(id),
                                        notification_type VARCHAR(50) NOT NULL,
                                        dispatched_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
                                        delivery_status VARCHAR(50) NOT NULL,
                                        cryptographic_hash VARCHAR(255) NOT NULL 
);

CREATE INDEX idx_obligations_status ON compliance_obligations(status);
CREATE INDEX idx_obligations_next_check ON compliance_obligations(next_verification_due);