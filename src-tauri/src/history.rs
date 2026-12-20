//! Local break history (SQLite) and today's numbers.

use crate::engine::{BreakKind, Outcome};
use chrono::{Duration, Local, NaiveTime, TimeZone};
use rusqlite::{Connection, params};
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DaySummary {
    pub taken: u32,
    pub postponed: u32,
    pub skipped: u32,
    pub emergency_exits: u32,
}

pub struct History {
    conn: Connection,
}

fn kind_str(k: BreakKind) -> &'static str {
    match k {
        BreakKind::Short => "short",
        BreakKind::Long => "long",
    }
}

fn outcome_str(o: Outcome) -> &'static str {
    match o {
        Outcome::Taken => "taken",
        Outcome::Postponed => "postponed",
        Outcome::Skipped => "skipped",
        Outcome::EmergencyExit => "emergency_exit",
    }
}

impl History {
    pub fn open(path: &Path) -> anyhow::Result<History> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> anyhow::Result<History> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> anyhow::Result<History> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS breaks (
                id INTEGER PRIMARY KEY,
                at INTEGER NOT NULL,
                kind TEXT NOT NULL,
                outcome TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS breaks_at ON breaks(at);
             CREATE TABLE IF NOT EXISTS activity (
                day INTEGER PRIMARY KEY,
                active INTEGER NOT NULL DEFAULT 0,
                glasses INTEGER NOT NULL DEFAULT 0,
                sessions INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS training (
                id INTEGER PRIMARY KEY,
                at INTEGER NOT NULL,
                kind TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS checkins (
                id INTEGER PRIMARY KEY,
                at INTEGER NOT NULL,
                score INTEGER NOT NULL,
                symptoms TEXT NOT NULL
             );",
        )?;
        Ok(History { conn })
    }

    pub fn add_activity(&self, day: i64, seconds: u64, glasses: i32, sessions: u32) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT INTO activity(day,active,glasses,sessions) VALUES (?1,?2,MAX(0,?3),?4)
             ON CONFLICT(day) DO UPDATE SET active=active+?2,glasses=MAX(0,glasses+?3),sessions=sessions+?4",
            params![day, seconds, glasses, sessions],
        )?;
        Ok(())
    }

    pub fn activity(&self, day: i64) -> anyhow::Result<(u64, u32, u32)> {
        use rusqlite::OptionalExtension;
        Ok(self.conn.query_row("SELECT active,glasses,sessions FROM activity WHERE day=?1",
            [day], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?.unwrap_or_default())
    }

    pub fn record(&self, at: i64, kind: BreakKind, outcome: Outcome) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT INTO breaks (at, kind, outcome) VALUES (?1, ?2, ?3)",
            params![at, kind_str(kind), outcome_str(outcome)],
        )?;
        Ok(())
    }

    /// Counts per outcome for `from <= at < to`.
    pub fn summary(&self, from: i64, to: i64) -> anyhow::Result<DaySummary> {
        let mut stmt = self
            .conn
            .prepare("SELECT outcome, COUNT(*) FROM breaks WHERE at >= ?1 AND at < ?2 GROUP BY outcome")?;
        let mut s = DaySummary::default();
        let rows = stmt.query_map(params![from, to], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?)))?;
        for row in rows {
            let (outcome, n) = row?;
            match outcome.as_str() {
                "taken" => s.taken = n,
                "postponed" => s.postponed = n,
                "skipped" => s.skipped = n,
                "emergency_exit" => s.emergency_exits = n,
                _ => {}
            }
        }
        Ok(s)
    }
}

impl History {
    /// `kind` is "mini" (in a long break) or "full" (5-minute session).
    pub fn record_training(&self, at: i64, kind: &str) -> anyhow::Result<()> {
        self.conn.execute("INSERT INTO training (at, kind) VALUES (?1, ?2)", params![at, kind])?;
        Ok(())
    }

    pub fn training_count(&self, from: i64, to: i64) -> anyhow::Result<u32> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM training WHERE at >= ?1 AND at < ?2",
            params![from, to],
            |r| r.get(0),
        )?)
    }

    pub fn record_checkin(&self, at: i64, score: u8, symptoms: &[String]) -> anyhow::Result<()> {
        self.conn.execute(
            "INSERT INTO checkins (at, score, symptoms) VALUES (?1, ?2, ?3)",
            params![at, score, serde_json::to_string(symptoms)?],
        )?;
        Ok(())
    }

    /// The latest check-in in `[from, to)`.
    pub fn checkin_on(&self, from: i64, to: i64) -> anyhow::Result<Option<(u8, Vec<String>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT score, symptoms FROM checkins WHERE at >= ?1 AND at < ?2 ORDER BY at DESC, id DESC LIMIT 1")?;
        let mut rows = stmt.query(params![from, to])?;
        Ok(match rows.next()? {
            Some(r) => {
                let symptoms: String = r.get(1)?;
                Some((r.get(0)?, serde_json::from_str(&symptoms).unwrap_or_default()))
            }
            None => None,
        })
    }

    /// One score per local day (latest that day), oldest first, ending today.
    pub fn checkin_series(&self, now: i64, days: u32) -> anyhow::Result<Vec<Option<u8>>> {
        let mut day = local_day_bounds(now);
        let mut out = Vec::with_capacity(days as usize);
        for _ in 0..days {
            out.push(self.checkin_on(day.0, day.1)?.map(|(s, _)| s));
            day = local_day_bounds(day.0 - 1);
        }
        out.reverse();
        Ok(out)
    }

    /// All history as CSV: breaks, then training, then check-ins, each oldest first.
    pub fn csv(&self) -> anyhow::Result<String> {
        let mut out = String::from("type,at_iso,kind_or_score,outcome_or_symptoms\r\n");
        let mut row = |cols: [&str; 4]| {
            let line: Vec<String> = cols.iter().map(|c| csv_field(c)).collect();
            out.push_str(&line.join(","));
            out.push_str("\r\n");
        };
        let mut stmt = self.conn.prepare("SELECT at, kind, outcome FROM breaks ORDER BY at, id")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?;
        for r in rows {
            let (at, kind, outcome) = r?;
            row(["break", &iso(at), &kind, &outcome]);
        }
        let mut stmt = self.conn.prepare("SELECT at, kind FROM training ORDER BY at, id")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (at, kind) = r?;
            row(["training", &iso(at), &kind, ""]);
        }
        let mut stmt = self.conn.prepare("SELECT at, score, symptoms FROM checkins ORDER BY at, id")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?)))?;
        for r in rows {
            let (at, score, symptoms) = r?;
            let list: Vec<String> = serde_json::from_str(&symptoms).unwrap_or_default();
            row(["checkin", &iso(at), &score.to_string(), &list.join(",")]);
        }
        let mut stmt = self.conn.prepare("SELECT day,active,glasses,sessions FROM activity ORDER BY day")?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let day = iso(r.get(0)?);
            for (column, key) in [(1, "active_seconds"), (2, "glasses"), (3, "focus_sessions")] {
                row(["activity", &day, key, &r.get::<_, i64>(column)?.to_string()]);
            }
        }
        Ok(out)
    }

    /// Delete every break, training session and check-in.
    pub fn clear_all(&self) -> anyhow::Result<()> {
        self.conn.execute_batch("DELETE FROM breaks; DELETE FROM training; DELETE FROM checkins; DELETE FROM activity;")?;
        Ok(())
    }

    /// Consecutive local days with training, ending today — or yesterday if
    /// today isn't done yet (the streak isn't lost until the day is over).
    pub fn training_streak(&self, now: i64) -> anyhow::Result<u32> {
        let mut day = local_day_bounds(now);
        if self.training_count(day.0, day.1)? == 0 {
            day = local_day_bounds(day.0 - 1);
        }
        let mut streak = 0;
        while self.training_count(day.0, day.1)? > 0 {
            streak += 1;
            day = local_day_bounds(day.0 - 1);
        }
        Ok(streak)
    }
}

/// Today's eye score, 0–100: 60 % share of finished breaks taken (full when none yet;
/// postpones aren't final), 20 % trained today, 20 % check-in score (half until checked in).
pub fn eye_score(s: &DaySummary, trained_today: bool, checkin: Option<u8>) -> u8 {
    let total = s.taken + s.skipped + s.emergency_exits;
    let breaks = if total == 0 { 1.0 } else { s.taken as f64 / total as f64 };
    let training = if trained_today { 20.0 } else { 0.0 };
    let feel = match checkin {
        Some(c) => 20.0 * (c.clamp(1, 5) - 1) as f64 / 4.0,
        None => 10.0,
    };
    (60.0 * breaks + training + feel).round() as u8
}

/// One CSV field, quoted per RFC 4180 when it holds a comma, quote or line break.
pub fn csv_field(v: &str) -> String {
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

fn iso(at: i64) -> String {
    Local.timestamp_opt(at, 0).single().map(|t| t.to_rfc3339()).unwrap_or_default()
}

/// Local midnight to the next local midnight around `now` (unix seconds).
pub fn local_day_bounds(now: i64) -> (i64, i64) {
    let local = Local.timestamp_opt(now, 0).single().unwrap_or_else(Local::now);
    let day = local.date_naive();
    let start_of = |d: chrono::NaiveDate| {
        Local
            .from_local_datetime(&d.and_time(NaiveTime::MIN))
            .earliest()
            .map(|t| t.timestamp())
            .unwrap_or(now)
    };
    (start_of(day), start_of(day + Duration::days(1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{BreakKind, Outcome};

    #[test]
    fn summary_counts_outcomes_in_range() {
        let h = History::open_in_memory().unwrap();
        for at in [100, 110, 120] {
            h.record(at, BreakKind::Short, Outcome::Taken).unwrap();
        }
        h.record(130, BreakKind::Short, Outcome::Postponed).unwrap();
        h.record(140, BreakKind::Long, Outcome::Skipped).unwrap();
        h.record(199, BreakKind::Short, Outcome::EmergencyExit).unwrap();
        h.record(250, BreakKind::Short, Outcome::Taken).unwrap();
        assert_eq!(
            h.summary(100, 200).unwrap(),
            DaySummary { taken: 3, postponed: 1, skipped: 1, emergency_exits: 1 }
        );
    }

    #[test]
    fn eye_score_full_formula() {
        let all = DaySummary { taken: 4, postponed: 2, skipped: 0, emergency_exits: 0 };
        assert_eq!(eye_score(&all, true, Some(5)), 100);
        assert_eq!(eye_score(&DaySummary::default(), false, None), 70);
        let half = DaySummary { taken: 1, postponed: 0, skipped: 1, emergency_exits: 0 };
        assert_eq!(eye_score(&half, false, Some(1)), 30);
        assert_eq!(eye_score(&half, true, Some(3)), 60);
    }

    #[test]
    fn csv_escapes_and_lists_all_rows() {
        assert_eq!(csv_field("plain"), "plain");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field("line\nbreak"), "\"line\nbreak\"");
        let h = History::open_in_memory().unwrap();
        h.record(1_000, BreakKind::Short, Outcome::Taken).unwrap();
        h.record(2_000, BreakKind::Long, Outcome::Skipped).unwrap();
        h.record_training(3_000, "mini").unwrap();
        h.record_checkin(4_000, 2, &["dry".to_string(), "flashes".to_string()]).unwrap();
        let csv = h.csv().unwrap();
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines[0], "type,at_iso,kind_or_score,outcome_or_symptoms");
        assert_eq!(lines.len(), 5);
        let iso = |t: i64| Local.timestamp_opt(t, 0).unwrap().to_rfc3339();
        assert_eq!(lines[1], format!("break,{},short,taken", iso(1_000)));
        assert_eq!(lines[2], format!("break,{},long,skipped", iso(2_000)));
        assert_eq!(lines[3], format!("training,{},mini,", iso(3_000)));
        assert_eq!(lines[4], format!("checkin,{},2,\"dry,flashes\"", iso(4_000)));
    }

    #[test]
    fn reset_clears_everything() {
        let h = History::open_in_memory().unwrap();
        h.record(10, BreakKind::Short, Outcome::Taken).unwrap();
        h.record_training(10, "full").unwrap();
        h.record_checkin(10, 4, &[]).unwrap();
        h.clear_all().unwrap();
        assert_eq!(h.csv().unwrap().lines().count(), 1);
    }

    #[test]
    fn file_db_persists() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("history.db");
        {
            let h = History::open(&p).unwrap();
            h.record(5, BreakKind::Long, Outcome::Taken).unwrap();
        }
        let h = History::open(&p).unwrap();
        assert_eq!(h.summary(0, 10).unwrap().taken, 1);
    }

    #[test]
    fn day_bounds_span_24h_and_contain_now() {
        let now = chrono::Local::now().timestamp();
        let (from, to) = local_day_bounds(now);
        assert!(from <= now && now < to);
        assert!((82_800..=90_000).contains(&(to - from)));
    }

    /// Noon, `k` local days before the day containing `now`.
    fn noon_days_ago(now: i64, k: i64) -> i64 {
        let (start, _) = local_day_bounds(now);
        let (s, _) = local_day_bounds(start - k * 86_400 + 43_200);
        s + 43_200
    }

    #[test]
    fn streak_counts_consecutive_days() {
        let now = chrono::Local::now().timestamp();
        let h = History::open_in_memory().unwrap();
        assert_eq!(h.training_streak(now).unwrap(), 0);
        for k in [0, 1, 2] {
            h.record_training(noon_days_ago(now, k), "mini").unwrap();
        }
        h.record_training(noon_days_ago(now, 4), "full").unwrap();
        assert_eq!(h.training_streak(now).unwrap(), 3);

        let h = History::open_in_memory().unwrap();
        h.record_training(noon_days_ago(now, 1), "full").unwrap();
        h.record_training(noon_days_ago(now, 2), "full").unwrap();
        assert_eq!(h.training_streak(now).unwrap(), 2, "today not done yet still keeps yesterday's streak");

        let h = History::open_in_memory().unwrap();
        h.record_training(noon_days_ago(now, 2), "full").unwrap();
        assert_eq!(h.training_streak(now).unwrap(), 0);
    }

    #[test]
    fn training_count_in_range() {
        let h = History::open_in_memory().unwrap();
        h.record_training(10, "mini").unwrap();
        h.record_training(20, "full").unwrap();
        h.record_training(30, "full").unwrap();
        assert_eq!(h.training_count(10, 30).unwrap(), 2);
    }

    #[test]
    fn checkin_series_has_gaps() {
        let now = chrono::Local::now().timestamp();
        let h = History::open_in_memory().unwrap();
        h.record_checkin(noon_days_ago(now, 2), 4, &["dry".to_string()]).unwrap();
        h.record_checkin(noon_days_ago(now, 0), 2, &[]).unwrap();
        h.record_checkin(noon_days_ago(now, 0) + 60, 3, &[]).unwrap();
        assert_eq!(h.checkin_series(now, 3).unwrap(), vec![Some(4), None, Some(3)]);
        let (from, to) = local_day_bounds(now);
        assert_eq!(h.checkin_on(from, to).unwrap(), Some((3, vec![])));
    }
}
