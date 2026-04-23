use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::{
        contact::Contact,
        message::{CreateMessagePayload, Message, MessageDirection, MessageStatus, MessageType},
    },
    errors::AppResult,
};

// ─── Outbound ─────────────────────────────────────────────────────────────────

pub async fn insert_message(
    pool: &PgPool,
    contact_id: &Uuid,
    payload: &CreateMessagePayload,
    wa_message_id: Option<&str>,
    status: MessageStatus,
) -> AppResult<Message> {
    let row = sqlx::query_as::<_, Message>(
        r#"
        INSERT INTO messages (
            id, wa_message_id, contact_id, phone_number, direction,
            message_type, status, content, template_name, category,
            error_message, sent_at, delivered_at, read_at, created_at, updated_at
        ) VALUES (
            gen_random_uuid(), $1, $2, $3,
            'outbound'::message_direction,
            $4::message_type, $5::message_status,
            $6, $7, $8,
            NULL, NOW(), NULL, NULL, NOW(), NOW()
        )
        RETURNING
            id, wa_message_id, contact_id, phone_number,
            direction, message_type, status,
            content, template_name, category, error_message,
            sent_at, delivered_at, read_at, created_at, updated_at
        "#
    )
    .bind(wa_message_id)
    .bind(contact_id)
    .bind(&payload.phone_number)
    .bind(payload.message_type.to_string().to_lowercase())
    .bind(status.to_string().to_lowercase())
    .bind(&payload.content)
    .bind(&payload.template_name)
    .bind(&payload.category)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

// ─── Inbound ──────────────────────────────────────────────────────────────────

pub async fn insert_inbound_message(
    pool: &PgPool,
    contact_id: &Uuid,
    phone_number: &str,
    wa_message_id: &str,
    message_type: MessageType,
    content: serde_json::Value,
) -> AppResult<Message> {
    let row = sqlx::query_as::<_, Message>(
        r#"
        INSERT INTO messages (
            id, wa_message_id, contact_id, phone_number, direction,
            message_type, status, content, template_name, category,
            error_message, sent_at, delivered_at, read_at, created_at, updated_at
        ) VALUES (
            gen_random_uuid(), $1, $2, $3,
            'inbound'::message_direction,
            $4::message_type, 'delivered'::message_status,
            $5, NULL, NULL, NULL, NOW(), NOW(), NULL, NOW(), NOW()
        )
        RETURNING
            id, wa_message_id, contact_id, phone_number,
            direction, message_type, status,
            content, template_name, category, error_message,
            sent_at, delivered_at, read_at, created_at, updated_at
        "#
    )
    .bind(wa_message_id)
    .bind(contact_id)
    .bind(phone_number)
    .bind(message_type.to_string().to_lowercase())
    .bind(content)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

// ─── Status Updates ────────────────────────────────────────────────────────────

pub async fn update_status_by_wa_id(
    pool: &PgPool,
    wa_message_id: &str,
    status: MessageStatus,
) -> AppResult<()> {
    // Update main status and updated_at
    sqlx::query(
        r#"
        UPDATE messages
        SET status = $1::message_status, updated_at = NOW()
        WHERE wa_message_id = $2
        "#
    )
    .bind(status.to_string().to_lowercase())
    .bind(wa_message_id)
    .execute(pool)
    .await?;

    // Also update specific timestamp based on status
    match status {
        MessageStatus::Delivered => {
            sqlx::query("UPDATE messages SET delivered_at = NOW() WHERE wa_message_id = $1")
                .bind(wa_message_id)
                .execute(pool)
                .await?;
        }
        MessageStatus::Read => {
            sqlx::query("UPDATE messages SET read_at = NOW() WHERE wa_message_id = $1")
                .bind(wa_message_id)
                .execute(pool)
                .await?;
        }
        _ => {}
    }

    Ok(())
}

pub async fn update_category_by_wa_id(
    pool: &PgPool,
    wa_message_id: &str,
    category: &str,
) -> AppResult<()> {
    sqlx::query("UPDATE messages SET category = $1, updated_at = NOW() WHERE wa_message_id = $2")
        .bind(category)
        .bind(wa_message_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ─── Queries ──────────────────────────────────────────────────────────────────

pub async fn list_messages(
    pool: &PgPool,
    filter: &crate::domain::message::MessageFilter,
) -> AppResult<(Vec<Message>, i64)> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(20).min(100).max(1);
    let offset = (page - 1) * per_page;

    let rows = sqlx::query_as::<_, Message>(
        r#"
        SELECT
            id, wa_message_id, contact_id, phone_number,
            direction, message_type, status,
            content, template_name, category, error_message,
            sent_at, delivered_at, read_at, created_at, updated_at
        FROM messages
        WHERE
            ($1::text IS NULL OR phone_number = $1)
            AND ($2::text IS NULL OR status = $2::message_status)
            AND ($3::text IS NULL OR direction = $3::message_direction)
            AND ($4::timestamptz IS NULL OR created_at >= $4)
            AND ($5::timestamptz IS NULL OR created_at <= $5)
        ORDER BY created_at DESC
        LIMIT $6 OFFSET $7
        "#
    )
    .bind(&filter.phone_number)
    .bind(filter.status.as_ref().map(|s| s.to_string().to_lowercase()))
    .bind(filter.direction.as_ref().map(|d| d.to_string().to_lowercase()))
    .bind(filter.from_date)
    .bind(filter.to_date)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let total: i64 = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*) FROM messages
        WHERE
            ($1::text IS NULL OR phone_number = $1)
            AND ($2::text IS NULL OR status = $2::message_status)
            AND ($3::text IS NULL OR direction = $3::message_direction)
            AND ($4::timestamptz IS NULL OR created_at >= $4)
            AND ($5::timestamptz IS NULL OR created_at <= $5)
        "#
    )
    .bind(filter.phone_number.as_deref())
    .bind(filter.status.as_ref().map(|s| s.to_string().to_lowercase()))
    .bind(filter.direction.as_ref().map(|d| d.to_string().to_lowercase()))
    .bind(filter.from_date)
    .bind(filter.to_date)
    .fetch_one(pool)
    .await?;

    Ok((rows, total))
}

pub async fn get_message_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Message>> {
    let row = sqlx::query_as::<_, Message>(
        r#"
        SELECT
            id, wa_message_id, contact_id, phone_number,
            direction, message_type, status,
            content, template_name, category, error_message,
            sent_at, delivered_at, read_at, created_at, updated_at
        FROM messages WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn upsert_contact_by_phone(
    pool: &sqlx::PgPool,
    phone_number: &str,
) -> AppResult<crate::domain::contact::Contact> {
    let row = sqlx::query_as::<_, crate::domain::contact::Contact>(
        r#"
        INSERT INTO contacts (id, phone_number, created_at, updated_at)
        VALUES (gen_random_uuid(), $1, NOW(), NOW())
        ON CONFLICT (phone_number) DO UPDATE SET updated_at = EXCLUDED.updated_at
        RETURNING id, phone_number, name, wa_id, profile_name, is_blocked, metadata, created_at, updated_at
        "#
    )
    .bind(phone_number)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

// ─── fmt shims ────────────────────────────────────────────────────────────────

impl std::fmt::Display for MessageStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageStatus::Pending => write!(f, "pending"),
            MessageStatus::Sent => write!(f, "sent"),
            MessageStatus::Delivered => write!(f, "delivered"),
            MessageStatus::Read => write!(f, "read"),
            MessageStatus::Failed => write!(f, "failed"),
        }
    }
}

impl std::fmt::Display for MessageDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageDirection::Outbound => write!(f, "outbound"),
            MessageDirection::Inbound => write!(f, "inbound"),
        }
    }
}

impl std::fmt::Display for MessageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            MessageType::Text => "text",
            MessageType::Template => "template",
            MessageType::Image => "image",
            MessageType::Video => "video",
            MessageType::Audio => "audio",
            MessageType::Document => "document",
            MessageType::Sticker => "sticker",
            MessageType::Location => "location",
            MessageType::Contacts => "contacts",
            MessageType::Interactive => "interactive",
            MessageType::Reaction => "reaction",
            MessageType::Unknown => "unknown",
        };
        write!(f, "{}", s)
    }
}
