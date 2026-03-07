use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ==========================================
// Venture-Grade Domain Models
// ==========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Tenant {
    pub id: Uuid,
    pub name: String,
    pub alert_webhook_url: Option<String>,
    pub alert_email: Option<String>,
    pub is_active: Option<bool>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct TargetCompany {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub corporate_name: String,
    pub tax_id: String,
    pub state_registration: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ComplianceObligation {
    pub id: Uuid,
    pub target_company_id: Uuid,
    pub obligation_type: String,
    pub status: String,
    pub expiration_date: Option<NaiveDate>,
    pub last_verified_at: Option<DateTime<Utc>>,
    pub next_verification_due: DateTime<Utc>,
    pub raw_evidence_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct NotificationAuditLog {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub compliance_obligation_id: Uuid,
    pub notification_type: String,
    pub dispatched_at: Option<DateTime<Utc>>,
    pub delivery_status: String,
    pub cryptographic_hash: String,
}