use sqlx::PgPool;

use crate::{
    domain::cost::{CategoryCost, CostFilter, CostLog, CostSummary},
    errors::AppResult,
};

pub async fn insert_cost_log(pool: &PgPool, log: &CostLog) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO cost_logs (id, message_id, phone_number, category, cost_usd, billed_at, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (message_id) DO NOTHING
        "#
    )
    .bind(log.id)
    .bind(log.message_id)
    .bind(&log.phone_number)
    .bind(&log.category)
    .bind(log.cost_usd)
    .bind(log.billed_at)
    .bind(log.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_cost_logs(
    pool: &PgPool,
    filter: &CostFilter,
) -> AppResult<(Vec<CostLog>, i64)> {
    let page = filter.page.unwrap_or(1).max(1);
    let per_page = filter.per_page.unwrap_or(20).min(100).max(1);
    let offset = (page - 1) * per_page;

    let rows = sqlx::query_as::<_, CostLog>(
        r#"
        SELECT id, message_id, phone_number, category, cost_usd, billed_at, created_at
        FROM cost_logs
        WHERE
            ($1::timestamptz IS NULL OR billed_at >= $1)
            AND ($2::timestamptz IS NULL OR billed_at <= $2)
            AND ($3::text IS NULL OR category = $3)
        ORDER BY billed_at DESC
        LIMIT $4 OFFSET $5
        "#
    )
    .bind(filter.from_date)
    .bind(filter.to_date)
    .bind(&filter.category)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let total: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM cost_logs WHERE ($1::timestamptz IS NULL OR billed_at >= $1) AND ($2::timestamptz IS NULL OR billed_at <= $2) AND ($3::text IS NULL OR category = $3)")
        .bind(filter.from_date)
        .bind(filter.to_date)
        .bind(&filter.category)
        .fetch_one(pool)
        .await?;

    Ok((rows, total))
}

pub async fn get_cost_summary(
    pool: &PgPool,
    period: &str,
    filter: &CostFilter,
) -> AppResult<CostSummary> {
    let breakdown = sqlx::query_as::<_, CategoryCost>(
        r#"
        SELECT
            category,
            COUNT(*) AS message_count,
            COALESCE(SUM(cost_usd), 0) AS cost_usd
        FROM cost_logs
        WHERE
            ($1::timestamptz IS NULL OR billed_at >= $1)
            AND ($2::timestamptz IS NULL OR billed_at <= $2)
        GROUP BY category
        ORDER BY cost_usd DESC
        "#
    )
    .bind(filter.from_date)
    .bind(filter.to_date)
    .fetch_all(pool)
    .await?;

    let total_messages: i64 = breakdown.iter().map(|b| b.message_count).sum();
    let total_cost_usd = breakdown.iter().map(|b| b.cost_usd).sum();

    Ok(CostSummary {
        period: period.to_string(),
        total_messages,
        total_cost_usd,
        breakdown,
    })
}
