//! Horário do pregão da B3 e validade das entradas do cache.

use chrono::{DateTime, Datelike, Duration, Timelike, Utc, Weekday};
use chrono_tz::America::Sao_Paulo;

use crate::models::{AssetType, SectionKind};

pub const TTL_DATA_OPEN_MIN: i64 = 15;
pub const TTL_DATA_CLOSED_HOURS: i64 = 12;
pub const TTL_DATA_FUND_HOURS: i64 = 24;
pub const TTL_NEWS_MIN: i64 = 30;

/// Segunda a sexta, das 10:00 (inclusive) às 17:55 (exclusive), horário de Brasília. Feriados não contam.
pub fn is_market_open(now: DateTime<Utc>) -> bool {
    let local = now.with_timezone(&Sao_Paulo);
    let weekday = !matches!(local.weekday(), Weekday::Sat | Weekday::Sun);
    let minutes = local.hour() * 60 + local.minute();
    weekday && (10 * 60..17 * 60 + 55).contains(&minutes)
}

pub fn ttl(section: SectionKind, asset_type: AssetType, now: DateTime<Utc>) -> Duration {
    match (section, asset_type) {
        (SectionKind::News, _) => Duration::minutes(TTL_NEWS_MIN),
        (SectionKind::Data, AssetType::Acao | AssetType::Bdr) => {
            if is_market_open(now) {
                Duration::minutes(TTL_DATA_OPEN_MIN)
            } else {
                Duration::hours(TTL_DATA_CLOSED_HOURS)
            }
        }
        (SectionKind::Data, _) => Duration::hours(TTL_DATA_FUND_HOURS),
    }
}

pub fn is_fresh(collected_at: DateTime<Utc>, section: SectionKind, asset_type: AssetType, now: DateTime<Utc>) -> bool {
    now - collected_at < ttl(section, asset_type, now)
}

pub fn cache_key(section: SectionKind, ticker: &str, asset_type: AssetType) -> String {
    format!("{}:{}:{}", section.as_str(), ticker, asset_type.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    // 17/11/2026 é uma terça; 21/11/2026 é um sábado. Brasília = UTC-3.
    fn utc(d: u32, h: u32, m: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, d, h, m, 0).unwrap()
    }

    #[test]
    fn pregao() {
        assert!(is_market_open(utc(17, 14, 0))); // terça 11:00
        assert!(!is_market_open(utc(17, 12, 59))); // terça 09:59
        assert!(!is_market_open(utc(17, 20, 55))); // terça 17:55
        assert!(!is_market_open(utc(21, 14, 0))); // sábado 11:00
    }

    #[test]
    fn validades() {
        let aberto = utc(17, 14, 0);
        let fechado = utc(21, 14, 0);
        assert_eq!(ttl(SectionKind::Data, AssetType::Acao, aberto), Duration::minutes(15));
        assert_eq!(ttl(SectionKind::Data, AssetType::Acao, fechado), Duration::hours(12));
        assert_eq!(ttl(SectionKind::Data, AssetType::Fii, aberto), Duration::hours(24));
        assert_eq!(ttl(SectionKind::News, AssetType::Acao, aberto), Duration::minutes(30));
        assert!(is_fresh(aberto - Duration::minutes(10), SectionKind::Data, AssetType::Acao, aberto));
        assert!(!is_fresh(aberto - Duration::minutes(20), SectionKind::Data, AssetType::Acao, aberto));
    }

    #[test]
    fn chave() {
        assert_eq!(cache_key(SectionKind::Data, "PETR4", AssetType::Acao), "data:PETR4:acao");
        assert_eq!(cache_key(SectionKind::News, "MXRF11", AssetType::Fii), "news:MXRF11:fii");
    }
}
