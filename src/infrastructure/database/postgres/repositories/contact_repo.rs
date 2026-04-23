use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::contact::{Contact, CreateContactPayload},
    errors::AppResult,
};

pub async fn insert_contact(pool: &PgPool, payload: &CreateContactPayload) -> AppResult<Contact> {
    let row = sqlx::query_as::<_, Contact>(
        r#"
        INSERT INTO contacts (id, phone_number, name, metadata, created_at, updated_at)
        VALUES (gen_random_uuid(), $1, $2, $3, NOW(), NOW())
        RETURNING id, phone_number, name, wa_id, profile_name, is_blocked, metadata, created_at, updated_at
        "#
    )
    .bind(&payload.phone_number)
    .bind(&payload.name)
    .bind(&payload.metadata)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn find_by_phone(pool: &PgPool, phone_number: &str) -> AppResult<Option<Contact>> {
    let row = sqlx::query_as::<_, Contact>(
        r#"
        SELECT id, phone_number, name, wa_id, profile_name, is_blocked, metadata, created_at, updated_at
        FROM contacts WHERE phone_number = $1
        "#
    )
    .bind(phone_number)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Contact>> {
    let row = sqlx::query_as::<_, Contact>(
        r#"
        SELECT id, phone_number, name, wa_id, profile_name, is_blocked, metadata, created_at, updated_at
        FROM contacts WHERE id = $1
        "#
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn upsert_by_wa_id(
    pool: &PgPool,
    wa_id: &str,
    profile_name: Option<&str>,
) -> AppResult<Contact> {
    let row = sqlx::query_as::<_, Contact>(
        r#"
        INSERT INTO contacts (id, phone_number, wa_id, profile_name, created_at, updated_at)
        VALUES (gen_random_uuid(), $1, $1, $2, NOW(), NOW())
        ON CONFLICT (phone_number) DO UPDATE
            SET wa_id = EXCLUDED.wa_id,
                profile_name = COALESCE(EXCLUDED.profile_name, contacts.profile_name),
                updated_at = EXCLUDED.updated_at
        RETURNING id, phone_number, name, wa_id, profile_name, is_blocked, metadata, created_at, updated_at
        "#
    )
    .bind(wa_id)
    .bind(profile_name)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

pub async fn list_contacts(pool: &PgPool, page: i64, per_page: i64) -> AppResult<(Vec<Contact>, i64)> {
    let per_page = per_page.min(100).max(1);
    let offset = (page.max(1) - 1) * per_page;

    let rows = sqlx::query_as::<_, Contact>(
        r#"
        SELECT id, phone_number, name, wa_id, profile_name, is_blocked, metadata, created_at, updated_at
        FROM contacts
        ORDER BY created_at DESC
        LIMIT $1 OFFSET $2
        "#
    )
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let total: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM contacts")
        .fetch_one(pool)
        .await?;

    Ok((rows, total))
}
