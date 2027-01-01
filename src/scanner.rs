use reqwest::header::HeaderMap;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::models::ParsedSoftware;

async fn target_req(client: &reqwest::Client, url: &str) -> Result<HeaderMap, AppError> {
    let resp = client.get(url).send().await?;
    Ok(resp.headers().clone())
}

fn parse_target_resp(headers: HeaderMap) -> Vec<ParsedSoftware> {
    let mut head_val = Vec::new();
    for (name, value) in headers.iter() {
        if name.eq("Server")
            || name.eq("X-Powered-By")
            || name.eq("X-AspNet-Version")
            || name.eq("X-AspNetMvc-Version")
            || name.eq("X-Generator")
            || name.eq("X-Powered-CMS")
        /*|| name.eq("Via")
        || name.eq("X-App-Version")
        || name.eq("X-Api-Version")
        || name.eq("X-Backend-Server")
        || name.eq("X-Release")*/
        {
            match value.to_str() {
                Ok(s) => {
                    let (soft_name, version) = get_name_and_ver(s);
                    if soft_name.is_empty() {
                        continue;
                    }
                    let soft = ParsedSoftware {
                        header: name.as_str().to_string(),
                        soft_name: soft_name.to_string(),
                        version: version.to_string(),
                        raw_value: s.to_string(),
                    };
                    head_val.push(soft);
                }
                Err(_) => continue,
            }
        }
    }
    head_val
}

async fn write_findings(
    state: &SqlitePool,
    target_id: i64,
    soft: ParsedSoftware,
) -> Result<(), AppError> {
    sqlx::query("INSERT INTO detected_software (target_id, header_name, software_name, version, raw_header_value) VALUES (?, ?, ?, ?, ?) ON CONFLICT(target_id, header_name, software_name) DO UPDATE SET version = excluded.version, raw_header_value = excluded.raw_header_value, detected_at = datetime('now')")
        .bind(target_id)
        .bind(soft.header)
        .bind(soft.soft_name)
        .bind(soft.version)
        .bind(soft.raw_value)
        .execute(state)
        .await?;
    Ok(())
}

fn get_name_and_ver(soft: &str) -> (&str, &str) {
    if let Some((name, ver)) = soft.split_once("/") {
        (name.trim(), ver.trim())
    } else if let Some((name, ver)) = soft.split_once(" ") {
        (name.trim(), ver.trim())
    } else {
        (soft, "")
    }
}

pub async fn scan_target(
    db: &SqlitePool,
    client: &reqwest::Client,
    id: i64,
) -> Result<(), AppError> {
    let url_opt = sqlx::query_scalar::<_, String>("SELECT url FROM targets WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?;

    let url = match url_opt {
        Some(u) => u,
        None => {
            let err_msg = format!("No target with id {id} found");
            return Err(AppError::NotFound(err_msg));
        }
    };

    let headers = target_req(client, &url).await?;

    let soft_vec = parse_target_resp(headers);

    for soft in soft_vec {
        write_findings(db, id, soft).await?;
    }

    sqlx::query("UPDATE targets SET last_checked_at = datetime('now') WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;

    Ok(())
}
