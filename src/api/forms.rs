//! The read-side form tables: the record detail, the history list, and the semester card — the
//! three places the client mapped server documents into display fields by hand.
//!
//! Each table is one function: the server's own documents in, the display-shaped fields out.
//! The client keeps the wording (error sentences stay Kotlin's); these tables carry the facts
//! and the unit normalisation, which is where the drift risk lives:
//!
//! - `recordDetailForm`: the detail read's field map (`RunHistoryMapping.toDetail`), including
//!   the one unit change the live contract established — the detail's `speed` is **minutes per
//!   kilometre** (2026-11-30 实机验收), ×60 into seconds for the pace renderer;
//! - `historyForm`: the list read's field map (`toRecord`) **plus** the credited table over the
//!   same rows, so the page's badges and the mileage footer come from one document (the engine
//!   underneath is `data/credited.rs`, the one the `creditedTable` door already answers with);
//! - `semesterCard`: the semester card's derivations (`ProfileMapping` + `SemesterWindow`), the
//!   context resolution across `home/page` and `v41`, and the record-derived counts — the counts
//!   rule reads the same `validTime` windows the credited engine does, so one mod read feeds both;
//! - `teacherList`: the binding read's field map (`TeacherMapping`, 2026-12-17 下放) — the
//!   `TeaClassResModel` document in, the `Teacher` rows plus the semester flags out, including the
//!   bound-row shape change (the bound teacher's `classResModels` keeps only the `myClass` row and
//!   the counts turn null) the binding screen must survive.

use serde_json::{json, Value};

use crate::data::credited;

/// `totalTime` is seconds; values above 100 000 are treated as already being milliseconds.
fn seconds_to_millis(value: i64) -> i64 {
    if value > 100_000 {
        value
    } else {
        value * 1000
    }
}

/// `startTime` is epoch seconds; values above 1e11 are treated as already being millis.
fn epoch_to_millis(value: i64) -> i64 {
    if value > 100_000_000_000 {
        value
    } else {
        value * 1000
    }
}

fn int_field(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<i64> {
    keys.iter().find_map(|key| obj.get(*key).and_then(Value::as_f64).map(|value| value as i64))
}

fn float_field(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| obj.get(*key).and_then(Value::as_f64))
}

fn text_field(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| obj.get(*key).and_then(Value::as_str))
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn bool_field(obj: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<bool> {
    obj.get(keys[0]).and_then(Value::as_bool)
}

// ── recordDetailForm ─────────────────────────────────────────────────────────────────────────

/// `RunHistoryDetailBean` → the detail card's fields.
///
/// Returns `record: null` when the detail carries no start time — the caller renders nothing,
/// the same answer `toDetail`'s `null` was.
pub fn record_detail_form(detail: &Value) -> Value {
    let Some(obj) = detail.as_object() else {
        return json!({ "record": serde_json::Value::Null });
    };
    let start = int_field(obj, &["startTime"]).unwrap_or(0);
    if start <= 0 {
        return json!({ "record": serde_json::Value::Null });
    }
    let valid_dis = int_field(obj, &["validDis"]).unwrap_or(0);
    json!({
        "record": {
            "uuid": text_field(obj, &["uuid"]),
            "rrid": int_field(obj, &["rrid"]).unwrap_or(0),
            "startedAtMillis": epoch_to_millis(start),
            "distanceMeters": int_field(obj, &["totalDis"]).unwrap_or(0),
            "validDistanceMeters": valid_dis,
            "durationSeconds": int_field(obj, &["totalTime"]).unwrap_or(0),
            "calorieKcal": int_field(obj, &["calorie"]).unwrap_or(0),
            "totalSteps": int_field(obj, &["totalSteps"]).unwrap_or(0),
            "avgStepFreq": int_field(obj, &["avgStepFreq"]).unwrap_or(0),
            // The detail's `speed` is minutes per kilometre; ×60 into seconds for the renderer.
            "paceSecondsPerKm": float_field(obj, &["speed"]).unwrap_or(0.0) * 60.0,
            "statusInfo": text_field(obj, &["statusInfo"]),
            "appealStatus": int_field(obj, &["appealStatus"]).unwrap_or(0),
            "canAppeal": int_field(obj, &["canAppeal"]).unwrap_or(0) == 1,
            "cheat": int_field(obj, &["isCheat"]).unwrap_or(0) == 1,
            "totalAscentMeters": int_field(obj, &["totalAscent"]).unwrap_or(0),
            "averagePowerWatts": int_field(obj, &["avgPower"]).unwrap_or(0),
            "complete": bool_field(obj, &["complete"]).unwrap_or(false),
        }
    })
}

// ── historyForm ──────────────────────────────────────────────────────────────────────────────

/// One list row's mapped fields, before the day-cap engine assigns the credited value.
struct HistoryRowFields {
    id: String,
    started_at_millis: i64,
    distance_meters: i64,
    valid_distance_meters: i64,
    duration_millis: i64,
    complete: bool,
    rrid: Option<i64>,
    invalid: bool,
}

/// The server's own review verdict on a list row. `status` is `0` on every normal run and
/// non-zero once a review (the monthly patrol included) withdraws the run; `appealStatus == 4`
/// is 申诉未通过. 2026-12-08 live sample: `status=2, appealStatus=4` on the row the official page
/// badges 无效, alongside `complete=true` — the automatic flag alone does not carry it.
fn official_review_invalid(obj: &serde_json::Map<String, Value>) -> bool {
    int_field(obj, &["status"]).unwrap_or(0) != 0
        || int_field(obj, &["appealStatus"]).unwrap_or(0) == 4
}

fn history_row_fields(bean: &Value, rule: &credited::CreditedRule, zone_offset: i64) -> Option<HistoryRowFields> {
    let obj = bean.as_object()?;
    let start = int_field(obj, &["startTime"]).unwrap_or(0);
    if start <= 0 {
        return None;
    }
    let rrid = int_field(obj, &["rrid"]).unwrap_or(0);
    let uuid = text_field(obj, &["uuid"]);
    let id = uuid.clone().unwrap_or_else(|| format!("remote-{rrid}"));
    let total_dis = int_field(obj, &["totalDis"]).unwrap_or(0);
    // 单条判定里程；字段缺失（或服务端给 0）时退回 totalDis——线上的 validDis 恒有值，
    // 但一条缺字段的记录不该因此被当成「计入 0」。
    let valid_dis = int_field(obj, &["validDis"]).filter(|value| *value > 0).unwrap_or(total_dis);
    let complete = bool_field(obj, &["complete"]).unwrap_or(false);
    let start_millis = epoch_to_millis(start);
    let invalid = credited::invalid_run(complete, rule, start_millis, zone_offset)
        || official_review_invalid(obj);
    let _row = credited::Row {
        id: id.clone(),
        start_millis,
        distance_meters: valid_dis,
        invalid,
    };
    Some(HistoryRowFields {
        id,
        started_at_millis: start_millis,
        distance_meters: total_dis,
        valid_distance_meters: valid_dis,
        duration_millis: seconds_to_millis(int_field(obj, &["totalTime"]).unwrap_or(0)),
        complete,
        rrid: if rrid > 0 { Some(rrid) } else { None },
        invalid,
    })
}

/// The row's document, credited value assigned by [`of_days`].
///
/// `invalid` is the badge the history page shows, and it is synced with the credited value
/// (2026-12-17 用户口径：计 0 必标无效): a row the engine credited 0 — a run below the floor,
/// outside the windows, withdrawn by review, **or one whose day budget was already spent** —
/// carries the same 无效 badge. The reverse (invalid rows credit 0) the engine already holds.
fn history_row_value(fields: &HistoryRowFields, credited_value: i64) -> Value {
    json!({
        "id": fields.id,
        "startedAtMillis": fields.started_at_millis,
        "distanceMeters": fields.distance_meters,
        "validDistanceMeters": fields.valid_distance_meters,
        "durationMillis": fields.duration_millis,
        "complete": fields.complete,
        "rrid": fields.rrid,
        "credited": credited_value,
        "invalid": fields.invalid || credited_value <= 0,
    })
}

/// The history list's table: the raw `records` bean array in, the display-shaped rows with
/// their credited verdicts out, in the caller's order. The `creditedTotal` is the day-capped
/// sum the footer quotes — the same engine the `creditedTable` door answers with.
///
/// Request: `{"records":[<RunHistoryBean>…],"mod":<school mod 原文>,"sex":<0|1>,
/// "zoneOffsetSeconds":<UTC 偏移秒>}`; a blank or unparsable mod truncates nothing (only
/// `complete` can invalidate), a malformed `timeWindows` span is the door's error.
pub fn history_form(input: &str) -> String {
    let request = match serde_json::from_str::<Value>(input) {
        Ok(value) => value,
        Err(error) => return json!({ "error": format!("invalid input: {error}") }).to_string(),
    };
    let Some(records) = request.get("records").and_then(Value::as_array) else {
        return json!({ "error": "missing records" }).to_string();
    };
    let zone_offset = match request.get("zoneOffsetSeconds").and_then(Value::as_i64) {
        Some(offset) => offset,
        None => return json!({ "error": "missing zoneOffsetSeconds" }).to_string(),
    };
    let mod_text = request.get("mod").and_then(Value::as_str).unwrap_or("");
    let sex = request.get("sex").and_then(Value::as_u64).unwrap_or(1) as usize;
    let rule = match credited::rule_from_mod_text(mod_text, sex) {
        Ok(rule) => rule,
        Err(cause) => return json!({ "error": cause }).to_string(),
    };
    // The credited value rides the day-cap engine (`of_days`), the same arithmetic the
    // `creditedTable` door answers with: a day's valid runs share the budget in start order.
    let parsed: Vec<HistoryRowFields> = records
        .iter()
        .filter_map(|bean| history_row_fields(bean, &rule, zone_offset))
        .collect();
    let day_rows: Vec<credited::Row> = parsed
        .iter()
        .map(|fields| credited::Row {
            id: fields.id.clone(),
            start_millis: fields.started_at_millis,
            distance_meters: fields.valid_distance_meters,
            invalid: fields.invalid,
        })
        .collect();
    let credited = credited::of_days(&day_rows, &rule.bounds, zone_offset);
    // `of_days` answers in day-group order (oldest day first, each day in start order), while
    // `parsed` keeps the server's page order (newest first). Join by id — zipping the two
    // sequences hands every row the value of a different day.
    let mut credited_by_id: std::collections::HashMap<&str, i64> =
        std::collections::HashMap::with_capacity(credited.len());
    for (id, value) in &credited {
        credited_by_id.insert(id, *value);
    }
    let rows: Vec<Value> = parsed
        .iter()
        .map(|fields| {
            let value = credited_by_id.get(fields.id.as_str()).copied().unwrap_or(0);
            history_row_value(fields, value)
        })
        .collect();
    let credited_total: i64 = credited.iter().map(|(_, value)| *value).sum();
    json!({ "rows": rows, "creditedTotal": credited_total }).to_string()
}

// ── semesterCard ─────────────────────────────────────────────────────────────────────────────

/// The semester card's table: the three context reads' data documents in, the card's derivations
/// out. Orchestration (which endpoint answered, what to retry) stays with the caller; the table
/// carries the values and the notes that name what was missing.
///
/// Request:
/// `{"homePageData":<home/page 的 data>|null,"personalData":<v41 的 data>|null,
/// "summaryData":<recordssummary 的 data>|null,"records":[<records 行>…]?,
/// "mod":<school mod 原文>?,"sex":<0|1>,"zoneOffsetSeconds":<UTC 偏移秒>,
/// "nowMillis":<墙钟>}`. The answer:
/// `{"homePage":{"sid","goalKm","sname","hasAnyUsefulField"}|null,"homeNote"?,
/// "personal":{"sid","sname"}|null,"personalNote"?,"summary":{...}|null,"summaryAllZero":bool,
/// "window":{"startDay","endDay","fraction"}|null（mod `validDate` 优先，缺时官方学期日历）,
/// "counts":{"count","valid"}|null}`.
pub fn semester_card(input: &str) -> String {
    let request = match serde_json::from_str::<Value>(input) {
        Ok(value) => value,
        Err(error) => return json!({ "error": format!("invalid input: {error}") }).to_string(),
    };
    let now_millis = match request.get("nowMillis").and_then(Value::as_i64) {
        Some(now) => now,
        None => return json!({ "error": "missing nowMillis" }).to_string(),
    };

    // The context: `home/page`'s `semesterInfoModel` is authoritative; `v41` only asked when no
    // sid came from it, keeping any goal home/page did send.
    let home_page = request.get("homePageData").filter(|value| !value.is_null());
    let model = home_page
        .and_then(Value::as_object)
        .and_then(|data| data.get("semesterInfoModel"))
        .filter(|model| !model.is_null());
    let home = model.and_then(|model| {
        let obj = model.as_object()?;
        let sid = int_field(obj, &["sid"]).unwrap_or(0);
        let goal_metres = float_field(obj, &["semesterGoal"]).filter(|value| *value > 0.0);
        let sname = text_field(obj, &["sname"]);
        let has_any_useful_field = sid > 0 || goal_metres.is_some() || sname.is_some();
        Some(json!({
            "sid": sid,
            "goalKm": goal_metres.map(|value| value / 1000.0),
            "sname": sname,
            "hasAnyUsefulField": has_any_useful_field,
        }))
    });
    let home_note = match (home_page, model) {
        (None, _) => None,
        (Some(_), None) => Some("homePage 没有返回学期数据".to_string()),
        (Some(_), Some(_)) if !home.as_ref().is_some_and(|home| home["hasAnyUsefulField"] == json!(true)) => {
            Some("homePage 没有学期号（也没有目标或学期名）".to_string())
        }
        (Some(_), Some(_)) if home.as_ref().is_some_and(|home| home["sid"] == json!(0)) => {
            Some("homePage 没有学期号".to_string())
        }
        _ => None,
    };
    let personal = request.get("personalData").filter(|value| !value.is_null()).and_then(Value::as_object).and_then(|obj| {
        let sid = int_field(obj, &["sid"]).filter(|sid| *sid > 0)?;
        Some(json!({"sid": sid, "sname": text_field(obj, &["sname"])}))
    });
    let personal_note = match (request.get("personalData").filter(|value| !value.is_null()), personal.clone()) {
        (None, _) => None,
        (Some(_), None) => Some("semesterInfo 没有给出学期号".to_string()),
        _ => None,
    };

    // The summary: all-zero is "no data for this semester", not a contract failure.
    let summary_data = request.get("summaryData").filter(|value| !value.is_null());
    let summary = summary_data.and_then(Value::as_object);
    let all_zero = summary
        .map(|obj| {
            int_field(obj, &["semesterDis"]).unwrap_or(0) <= 0
                && int_field(obj, &["semesterCount"]).unwrap_or(0) <= 0
                && int_field(obj, &["semesterValidDis"]).unwrap_or(0) <= 0
                && int_field(obj, &["semesterValidCount"]).unwrap_or(0) <= 0
                && text_field(obj, &["sname"]).is_none()
        })
        .unwrap_or(true);
    let counts = record_counts(request.get("records"), &request, now_millis);
    let goal_km = home
        .as_ref()
        .and_then(|home| home.get("goalKm"))
        .filter(|goal| !goal.is_null())
        .and_then(Value::as_f64);
    let summary_table = if summary_data.is_none() {
        None
    } else if all_zero {
        None
    } else {
        let obj = summary.unwrap();
        let valid_dis = int_field(obj, &["semesterValidDis"]).unwrap_or(0);
        let distance_km = valid_dis as f64 / 1000.0;
        let server_count = int_field(obj, &["semesterCount"]).unwrap_or(0);
        let server_valid_count = int_field(obj, &["semesterValidCount"]).unwrap_or(0);
        // 服务器自己的两个计数键恒 0（死字段）：条数从 records 自己数，失败回落到服务端字段。
        let summary_table = json!({
            "distanceKm": distance_km,
            "goalKm": goal_km,
            "progressPercent": goal_km.filter(|goal| *goal > 0.0)
                .map(|goal| ((distance_km / goal) * 100.0) as i64).map(|value| value.clamp(0, 100)),
            "validKm": distance_km,
            "sname": text_field(obj, &["sname"])
                .or_else(|| home.as_ref().and_then(|home| home.get("sname")).and_then(Value::as_str).map(str::to_string)),
            "semesterCount": counts.as_ref().map(|counts| counts.0).filter(|count| *count >= 0)
                .or_else(|| take_if_positive(server_count)),
            "semesterValidCount": counts.as_ref().map(|counts| counts.1).filter(|count| *count >= 0)
                .or_else(|| take_if_positive(server_valid_count)),
        });
        Some(summary_table)
    };

    // The date bar: the mod's `validDate` first — strict, start before end — else the official
    // calendar span of the same semester, the same mod-first shape as the fence source. Without
    // either the card omits the bar.
    let zone_offset = request.get("zoneOffsetSeconds").and_then(Value::as_i64).unwrap_or(0);
    let season = mod_season(&request)
        .or_else(|| official_season(&request, home.as_ref(), personal.as_ref(), zone_offset));
    let window = season.and_then(|season| {
        if season.0 >= season.1 {
            return None;
        }
        let day = (now_millis + zone_offset * 1000).div_euclid(86_400_000);
        let total = season.1 - season.0;
        let fraction = if total <= 0 {
            1.0
        } else {
            (((day - season.0) as f64) / (total as f64)).clamp(0.0, 1.0)
        };
        Some(json!({"startDay": season.0, "endDay": season.1, "fraction": fraction}))
    });

    json!({
        "homePage": home,
        "homeNote": home_note,
        "personal": personal,
        "personalNote": personal_note,
        "summary": summary_table,
        "summaryAllZero": all_zero,
        "window": window,
        "counts": counts.map(|counts| json!({"count": counts.0, "valid": counts.1})),
    })
    .to_string()
}

fn take_if_positive(value: i64) -> Option<i64> {
    (value > 0).then_some(value)
}

// ── teacherList ──────────────────────────────────────────────────────────────────────────────

/// `campusId` is the 教职工号 printed under the name on the official binding page — a string on
/// the wire; a number-typed value still reads, the way Gson coerced it for `entity.TeacherResModel`.
fn staff_no_of(row: &serde_json::Map<String, Value>) -> Option<String> {
    row.get("campusId")
        .and_then(|value| {
            value
                .as_str()
                .map(str::to_string)
                .or_else(|| value.as_i64().map(|number| number.to_string()))
        })
        .filter(|text| !text.is_empty())
}

fn class_names_of(classes: &[Value]) -> Vec<String> {
    classes
        .iter()
        .filter_map(|class| class["className"].as_str())
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .collect()
}

/// One class a teacher may be bound through (`ClassResModel`). `maxStudent`/`studentCount` turn
/// **null** on a bound teacher's rows — carried as null, not coerced to a number.
fn class_value(class: &Value) -> Option<Value> {
    let obj = class.as_object()?;
    Some(json!({
        "cid": int_field(obj, &["cid"]).unwrap_or(0),
        "className": text_field(obj, &["className"]),
        "myClass": bool_field(obj, &["myClass"]).unwrap_or(false),
        "maxStudent": obj.get("maxStudent").filter(|value| value.is_i64() || value.is_u64()).and_then(Value::as_i64),
        "studentCount": obj.get("studentCount").filter(|value| value.is_i64() || value.is_u64()).and_then(Value::as_i64),
    }))
}

/// One `TeacherResModel` row → the `Teacher` document the binding screen renders. `mid == 0` or a
/// blank name drops the row; duplicates collapse on `mid`, first wins — the Kotlin
/// `distinctBy(Teacher::id)` order.
fn teacher_value(row: &Value) -> Option<Value> {
    let obj = row.as_object()?;
    let mid = int_field(obj, &["mid"]).unwrap_or(0);
    if mid == 0 {
        return None;
    }
    let name = text_field(obj, &["teacherName"])?;
    let classes: Vec<Value> = obj
        .get("classResModels")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().filter_map(class_value).collect())
        .unwrap_or_default();
    // The bound class is the one flagged myClass; otherwise the first class the teacher runs.
    let primary = classes
        .iter()
        .find(|class| class["myClass"] == json!(true))
        .or_else(|| classes.first());
    let class_names = class_names_of(&classes);
    let class_name = primary
        .and_then(|class| class["className"].as_str())
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .or_else(|| class_names.first().cloned())
        .unwrap_or_else(|| "未提供课程".to_string());
    Some(json!({
        "id": format!("api-{mid}"),
        "name": name,
        "title": "教师",
        "className": class_name,
        "staffNo": staff_no_of(obj),
        "tags": class_names,
        "classId": primary.map(|class| class["cid"].clone()),
        "teacherMid": mid,
        "classes": classes,
        "isBound": bool_field(obj, &["myTeacher"]).unwrap_or(false),
    }))
}

/// The teacher binding read's table: `student/get/class`'s `data` document in, the display-shaped
/// teacher rows plus the semester flags out (the `TeacherMapping` mapping, 2026-12-17 下放).
///
/// Request: `{"data":<student/get/class 的 data>}`. The answer:
/// `{"teachers":[{id,name,title,className,staffNo,tags,classId,teacherMid,classes,isBound}…],
/// "quitClass":<bool>,"semesterName":<string>|null,"boundTeacher":<id>|null}` — `boundTeacher` is
/// the row the server flagged `myTeacher` (first if several), `null` when every row is false, which
/// is what a quit semester looks like. Rows are deduplicated on `mid`, first wins.
pub fn teacher_list(input: &str) -> String {
    let request = match serde_json::from_str::<Value>(input) {
        Ok(value) => value,
        Err(error) => return json!({ "error": format!("invalid input: {error}") }).to_string(),
    };
    let Some(data) = request.get("data").filter(|value| !value.is_null()) else {
        return json!({ "error": "missing data" }).to_string();
    };
    let Some(obj) = data.as_object() else {
        return json!({ "error": "data is not an object" }).to_string();
    };
    let rows = obj.get("teacherResModels").and_then(Value::as_array);
    let mut teachers = Vec::new();
    let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
    for row in rows.into_iter().flatten() {
        let Some(teacher) = teacher_value(row) else { continue };
        let mid = teacher["teacherMid"].as_i64().unwrap_or(0);
        if !seen.insert(mid) {
            continue;
        }
        teachers.push(teacher);
    }
    let bound = teachers
        .iter()
        .find(|teacher| teacher["isBound"] == json!(true))
        .map(|teacher| teacher["id"].clone());
    json!({
        "teachers": teachers,
        "quitClass": int_field(obj, &["quitClass"]).unwrap_or(0) == 1,
        "semesterName": text_field(obj, &["semesterName"]),
        "boundTeacher": bound,
    })
    .to_string()
}



/// The mod's `validDate`, first slot that carries one, strict `YYYY-MM-DD`.
fn mod_season(request: &Value) -> Option<(i64, i64)> {
    let text = request.get("mod").and_then(Value::as_str)?;
    let rule = credited::rule_from_mod_text(text, request.get("sex").and_then(Value::as_u64).unwrap_or(1) as usize).ok()?;
    let season = rule.season?;
    Some((season.start_day, season.end_day))
}

/// An epoch-millis date field as the epoch day of its local calendar date: the millis are the
/// server's local midnight, so +offset floors onto that date.
fn epoch_day_of(value: Option<&Value>, zone_offset: i64) -> Option<i64> {
    Some((value?.as_i64()? + zone_offset * 1000).div_euclid(86_400_000))
}

/// The official semester calendar, the date bar's fallback when the mod carries no `validDate`:
/// the `home/page` `semesterInfo` entry whose sid is the current one, else `v41`'s own pair.
/// Both carry `startDate`/`endDate` as epoch millis (entity `homepage.SemesterInfo`'s longs);
/// `v41` ignores its body and always answers the current semester.
fn official_season(
    request: &Value,
    home: Option<&Value>,
    personal: Option<&Value>,
    zone_offset: i64,
) -> Option<(i64, i64)> {
    let sid = home
        .and_then(|home| home["sid"].as_i64())
        .filter(|sid| *sid > 0)
        .or_else(|| personal.and_then(|personal| personal["sid"].as_i64()))?;
    let from_home = request
        .get("homePageData")
        .filter(|data| !data.is_null())
        .and_then(|data| data.get("semesterInfo"))
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| row.get("sid").and_then(Value::as_i64) == Some(sid)))
        .and_then(|row| {
            Some((
                epoch_day_of(row.get("startDate"), zone_offset)?,
                epoch_day_of(row.get("endDate"), zone_offset)?,
            ))
        });
    from_home.or_else(|| {
        let personal = request.get("personalData").filter(|data| !data.is_null())?;
        Some((
            epoch_day_of(personal.get("startDate"), zone_offset)?,
            epoch_day_of(personal.get("endDate"), zone_offset)?,
        ))
    })
}

/// 「跑了几次」从 records 自己数：条数即行数，有效次数与历史页同一条判定——未 `complete`、
/// 开跑在 mod `validTime` 窗外（`complete` 只审跑本身，窗外开跑服务端收了却不计
/// 里程），人工复查撤了成绩（`status != 0` / `appealStatus == 4`，2026-12-08 线上：月巡
/// 撤成绩后 complete 仍 true，少扣它两个数就差 1），**或当日预算耗尽后计入 0 的行**（与
/// 历史页徽标同一口径，2026-12-17 用户口径：计 0 必无效——一次跑满了日上限的当天，其后
/// 的跑计入 0，自然也不该算一次有效）。`records` 缺省时返回 None，卡片里程照常、次数回落
/// 到服务端字段。
fn record_counts(records: Option<&Value>, request: &Value, _now_millis: i64) -> Option<(i64, i64)> {
    let rows = records?.as_array()?;
    let zone_offset = request.get("zoneOffsetSeconds").and_then(Value::as_i64).unwrap_or(0);
    let rule = credited::rule_from_mod_text(
        request.get("mod").and_then(Value::as_str).unwrap_or(""),
        request.get("sex").and_then(Value::as_u64).unwrap_or(1) as usize,
    )
    .ok()?;
    // The same engine the history page's badges ride: a row the day-cap left with 0 credits
    // counts as invalid there, and it is not a valid run here either. Rows without a usable
    // startTime never reach the engine (the history table drops them the same way). The rows
    // are keyed by index: test documents without a uuid share the same `remote-0` id, and an
    // id-keyed map would fold them onto one entry.
    let parsed: Vec<HistoryRowFields> = rows
        .iter()
        .filter_map(|bean| history_row_fields(bean, &rule, zone_offset))
        .collect();
    let count = rows.len() as i64;
    let day_rows: Vec<credited::Row> = parsed
        .iter()
        .map(|fields| credited::Row {
            id: fields.id.clone(),
            start_millis: fields.started_at_millis,
            distance_meters: fields.valid_distance_meters,
            invalid: fields.invalid,
        })
        .collect();
    let credited = credited::of_days(&day_rows, &rule.bounds, zone_offset);
    let valid = credited
        .iter()
        .filter(|&(_, value)| *value > 0)
        .count() as i64;
    Some((count, valid))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_detail_table_normalises_the_units() {
        let detail = json!({
            "uuid": "u-1", "rrid": 7, "startTime": 1_760_000_000,
            "totalDis": 6168, "validDis": 6168, "totalTime": 2609,
            "calorie": 430, "totalSteps": 5087, "avgStepFreq": 117,
            "speed": 8.2, "statusInfo": "达标", "appealStatus": 0, "canAppeal": 0,
            "totalAscent": 35, "avgPower": 210, "complete": true,
        });
        let answer: Value = serde_json::from_str(&record_detail_form(&detail).to_string()).unwrap();
        let record = &answer["record"];
        assert_eq!(record["startedAtMillis"], 1_760_000_000_000i64, "epoch seconds → millis");
        assert_eq!(record["paceSecondsPerKm"], 8.2 * 60.0, "min/km ×60 → s/km（浮点原样带过，渲染层圆整）");
        assert_eq!(record["canAppeal"], false);
        assert_eq!(record["complete"], true);
        assert_eq!(record["cheat"], false, "no isCheat key reads as not flagged");
        // A detail the patrol flagged: isCheat carries the review verdict.
        let flagged: Value =
            serde_json::from_str(&record_detail_form(&json!({"startTime": 1_760_000_000, "isCheat": 1})).to_string()).unwrap();
        assert_eq!(flagged["record"]["cheat"], true);
        // No start time: the caller renders nothing.
        let answer: Value = serde_json::from_str(&record_detail_form(&json!({"rrid": 7})).to_string()).unwrap();
        assert!(answer["record"].is_null());
    }

    #[test]
    fn the_history_table_maps_and_credits_in_one_pass() {
        let request = json!({
            "records": [
                {"uuid": "a", "rrid": 1, "startTime": 1_760_000_000, "totalDis": 6760, "validDis": 6760, "totalTime": 1800, "complete": true},
                {"uuid": "b", "rrid": 2, "startTime": 1_760_086_400, "totalDis": 5100, "validDis": 5100, "totalTime": 900, "complete": true},
                {"uuid": null, "rrid": 3, "startTime": 1_760_100_000, "totalDis": 8720, "validDis": 8720, "totalTime": 900, "complete": false},
                {"rrid": 4},
            ],
            "mod": r#"{"policy":{"distanceBandBySex":[[1000,5000.0],[1500,8000.0]]}}"#,
            "sex": 1, "zoneOffsetSeconds": 28800,
        });
        let answer: Value = serde_json::from_str(&history_form(&request.to_string())).unwrap();
        let rows = answer["rows"].as_array().unwrap();
        // The row without a start time is dropped, the way `toRecord`'s null was.
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["id"], "a");
        assert_eq!(rows[0]["startedAtMillis"], 1_760_000_000_000i64);
        assert_eq!(rows[0]["credited"], 6760);
        assert_eq!(rows[2]["id"], "remote-3", "an id-less row takes the caller's fallback");
        assert_eq!(rows[2]["credited"], 0, "a complete=false record scores nothing");
        assert_eq!(rows[2]["rrid"], 3);
        assert_eq!(answer["creditedTotal"], 11_860i64);
        // A malformed window span is the door's error, the strict reading.
        let bad = json!({
            "records": [], "mod": r#"{"policy":{"timeWindows":[["6am","21:00:00"]]}}"#,
            "sex": 1, "zoneOffsetSeconds": 28800,
        });
        let answer: Value = serde_json::from_str(&history_form(&bad.to_string())).unwrap();
        assert!(answer["error"].as_str().unwrap().contains("timeWindows"));
    }

    #[test]
    fn the_history_table_keeps_each_days_credit_on_its_own_row() {
        // The server answers newest first; the day-cap engine answers oldest day first. Every
        // row must still receive its own value (the 2026-12-08 phone report: the whole table
        // showed the reversed list's numbers).
        let request = json!({
            "records": [
                {"uuid": "newest", "rrid": 1, "startTime": 1_760_086_400, "totalDis": 8305, "validDis": 8305, "totalTime": 3600, "complete": true},
                {"uuid": "late", "rrid": 2, "startTime": 1_760_007_200, "totalDis": 5099, "validDis": 5099, "totalTime": 1800, "complete": true},
                {"uuid": "early", "rrid": 3, "startTime": 1_760_000_000, "totalDis": 6760, "validDis": 6760, "totalTime": 1800, "complete": true},
            ],
            "mod": r#"{"policy":{"distanceBandBySex":[[1500,8000.0],[1500,8000.0]]}}"#,
            "sex": 1, "zoneOffsetSeconds": 28800,
        });
        let answer: Value = serde_json::from_str(&history_form(&request.to_string())).unwrap();
        let rows = answer["rows"].as_array().unwrap();
        assert_eq!(rows[0]["id"], "newest");
        assert_eq!(rows[0]["credited"], 8000, "its own single-day run, capped");
        assert_eq!(rows[1]["id"], "late");
        assert_eq!(rows[1]["credited"], 1240, "the day's remainder after the earlier run");
        assert_eq!(rows[2]["id"], "early");
        assert_eq!(rows[2]["credited"], 6760);
        assert_eq!(answer["creditedTotal"], 16_000i64);
    }

    #[test]
    fn the_official_review_verdict_withdraws_a_complete_run() {
        // 2026-12-08 live: the patrol-flagged run keeps complete=true; the list's status=2 and
        // appealStatus=4 carry the verdict (detail: isCheat=1, 可疑). A complete run with an
        // unsuccessfully appealed review counts the same way.
        let request = json!({
            "records": [
                {"uuid": "flagged", "rrid": 1, "startTime": 1_760_000_000, "totalDis": 7956, "validDis": 7956, "totalTime": 3000, "complete": true, "status": 2, "appealStatus": 4},
                {"uuid": "appeal-only", "rrid": 2, "startTime": 1_760_100_000, "totalDis": 5000, "validDis": 5000, "totalTime": 1800, "complete": true, "status": 0, "appealStatus": 4},
                {"uuid": "normal", "rrid": 3, "startTime": 1_760_200_000, "totalDis": 5000, "validDis": 5000, "totalTime": 1800, "complete": true, "status": 0, "appealStatus": 0},
            ],
            "mod": "", "sex": 1, "zoneOffsetSeconds": 28800,
        });
        let answer: Value = serde_json::from_str(&history_form(&request.to_string())).unwrap();
        let rows = answer["rows"].as_array().unwrap();
        assert_eq!(rows[0]["invalid"], true);
        assert_eq!(rows[0]["credited"], 0, "a withdrawn run spends no day budget");
        assert_eq!(rows[1]["invalid"], true, "appeal rejected withdraws it even with status 0");
        assert_eq!(rows[2]["invalid"], false);
        assert_eq!(rows[2]["credited"], 5000);
        assert_eq!(answer["creditedTotal"], 5000i64);
    }

    #[test]
    fn a_budget_spent_row_carries_the_invalid_badge_and_leaves_the_valid_count() {
        // 2026-12-17 用户口径（11.19 线上：当日 13:23 的 8000 m 吃满上限，其后四条计入 0 却
        // 不带无效徽标，唯一标了的 20:37 是同一成因）：计入 0 必标无效，徽标与计入同源；
        // 有效次数按同一判定，预算耗尽的行不再是「有效次数」里的一次。
        let request = json!({
            "records": [
                {"uuid": "first", "rrid": 1, "startTime": 1_760_000_000, "totalDis": 8000, "validDis": 8000, "totalTime": 3600, "complete": true},
                {"uuid": "spent-1", "rrid": 2, "startTime": 1_760_006_000, "totalDis": 3520, "validDis": 3520, "totalTime": 1344, "complete": true},
                {"uuid": "spent-2", "rrid": 3, "startTime": 1_760_012_000, "totalDis": 1980, "validDis": 1980, "totalTime": 850, "complete": true},
            ],
            "mod": r#"{"policy":{"distanceBandBySex":[[1500,8000.0],[1500,8000.0]]}}"#,
            "sex": 1, "zoneOffsetSeconds": 28800,
        });
        let answer: Value = serde_json::from_str(&history_form(&request.to_string())).unwrap();
        let rows = answer["rows"].as_array().unwrap();
        assert_eq!(rows[0]["credited"], 8000);
        assert_eq!(rows[0]["invalid"], false, "the run that spent the day's budget is valid");
        assert_eq!(rows[1]["credited"], 0);
        assert_eq!(rows[1]["invalid"], true, "a budget-spent row carries the 无效 badge (2026-11-19's missing four)");
        assert_eq!(rows[2]["credited"], 0);
        assert_eq!(rows[2]["invalid"], true);

        // The same rows through the semester card's counter: two runs, one valid.
        let card = json!({
            "homePageData": {"semesterInfoModel": {"sid": 9617}},
            "summaryData": {"semesterValidDis": 8000},
            "records": [
                {"startTime": 1_760_000_000, "complete": true, "validDis": 8000, "totalDis": 8000, "totalTime": 3600},
                {"startTime": 1_760_006_000, "complete": true, "validDis": 3520, "totalDis": 3520, "totalTime": 1344},
                {"startTime": 1_760_012_000, "complete": true, "validDis": 1980, "totalDis": 1980, "totalTime": 850},
            ],
            "mod": r#"{"policy":{"distanceBandBySex":[[1500,8000.0],[1500,8000.0]]}}"#,
            "sex": 1, "zoneOffsetSeconds": 28800,
            "nowMillis": 1_760_200_000_000i64,
        });
        let counts: Value = serde_json::from_str(&semester_card(&card.to_string())).unwrap();
        assert_eq!(counts["counts"]["count"], 3);
        assert_eq!(counts["counts"]["valid"], 1, "the budget-spent rows are not valid runs");
    }

    #[test]
    fn the_semester_card_resolves_the_context_and_derives_the_counts() {
        let request = json!({
            "homePageData": {"semesterInfoModel": {"sid": 9617, "semesterGoal": 8000.0, "sname": "2026 秋"}},
            "summaryData": {"semesterDis": 60000, "semesterCount": 0, "semesterValidDis": 51000, "semesterValidCount": 0, "sname": ""},
            "records": [
                {"startTime": 1_760_000_000, "complete": true, "validDis": 3000, "totalDis": 3000, "totalTime": 1200},
                {"startTime": 1_760_090_000, "complete": false, "validDis": 2000, "totalDis": 2000, "totalTime": 800},
                {"startTime": 1_760_050_000, "complete": true, "validDis": 2000, "totalDis": 2000, "totalTime": 800},
            ],
            "mod": r#"{"policy":{"timeWindows":[["06:00:00","21:00:00"]]}}"#,
            "sex": 1, "zoneOffsetSeconds": 28800,
            "nowMillis": 1_760_000_000_000i64,
        });
        let answer: Value = serde_json::from_str(&semester_card(&request.to_string())).unwrap();
        assert_eq!(answer["homePage"]["sid"], 9617);
        assert_eq!(answer["homePage"]["goalKm"], 8.0);
        assert_eq!(answer["homeNote"], serde_json::Value::Null);
        // 死字段恒 0 → 条数从 records 自己数：3 行，第 2 行 complete=false 不计，第 3 行
        // 开跑在 13:36（窗内）计入，第 1 行 13:06 同样在窗内。
        assert_eq!(answer["summary"]["semesterCount"], 3);
        assert_eq!(answer["summary"]["semesterValidCount"], 2);
        assert_eq!(answer["summary"]["distanceKm"], 51.0);
        assert_eq!(answer["summary"]["progressPercent"], 100, "637 截断后按 Kotlin 的 coerceIn(0,100) 收到 100");
        assert_eq!(answer["summary"]["sname"], "2026 秋");
    }

    #[test]
    fn the_semester_card_falls_back_to_v41_and_omits_the_window_without_a_season() {
        let request = json!({
            "homePageData": {"semesterInfoModel": {"sid": 0, "sname": ""}},
            "personalData": {"sid": 9617, "sname": "2026 秋"},
            "summaryData": {"semesterValidDis": 51000},
            "nowMillis": 1_760_000_000_000i64,
        });
        let answer: Value = serde_json::from_str(&semester_card(&request.to_string())).unwrap();
        assert_eq!(answer["homeNote"], "homePage 没有学期号（也没有目标或学期名）");
        assert_eq!(answer["personal"]["sid"], 9617);
        assert_eq!(answer["summary"]["goalKm"], serde_json::Value::Null, "v41's goal is deliberately not read");
        assert!(answer["summary"]["semesterCount"].is_null(), "no records → the dead field's 0 also fails the >0 takeIf, null like Kotlin");
        assert!(answer["window"].is_null(), "no mod and no official dates, no date bar");
    }

    #[test]
    fn the_semester_cards_valid_count_drops_review_withdrawn_runs() {
        // 2026-12-09 报告：账号两条人工复查无效（status=2/appealStatus=4，complete 仍 true），
        // 卡片的跑步次数与有效次数只差 1——旧读法漏扣复查撤成绩的记录，与里程不同步。
        let request = json!({
            "homePageData": {"semesterInfoModel": {"sid": 9617}},
            "summaryData": {"semesterValidDis": 51000, "semesterCount": 0, "semesterValidCount": 0},
            "records": [
                {"startTime": 1_760_000_000, "complete": true, "status": 2, "appealStatus": 4, "validDis": 3000, "totalDis": 3000, "totalTime": 1200},
                {"startTime": 1_760_100_000, "complete": true, "status": 0, "appealStatus": 4, "validDis": 2000, "totalDis": 2000, "totalTime": 800},
                {"startTime": 1_760_200_000, "complete": true, "status": 0, "appealStatus": 0, "validDis": 5000, "totalDis": 5000, "totalTime": 2000},
                {"startTime": 1_760_300_000, "complete": true, "status": 0, "appealStatus": 0, "validDis": 5000, "totalDis": 5000, "totalTime": 2000},
            ],
            "mod": "", "sex": 1, "zoneOffsetSeconds": 28800,
            "nowMillis": 1_760_000_000_000i64,
        });
        let answer: Value = serde_json::from_str(&semester_card(&request.to_string())).unwrap();
        assert_eq!(answer["summary"]["semesterCount"], 4);
        assert_eq!(answer["summary"]["semesterValidCount"], 2, "the two review-flagged rows stay in the count but not the valid one");
    }

    #[test]
    fn the_semester_card_falls_back_to_the_official_calendar_without_a_mod() {
        // mod 没带 validDate：日期条转官方学期日历，home/page 的 semesterInfo 按 sid 取行，
        // 起止是 epoch 毫秒（entity homepage.SemesterInfo 的 long，2026-12-16 定谳）。
        let zone = 28800i64;
        let request = json!({
            "homePageData": {
                "semesterInfoModel": {"sid": 9617, "sname": "2026 秋"},
                "semesterInfo": [
                    {"sid": 9616, "sname": "2026 春", "startDate": 0, "endDate": 0},
                    {"sid": 9617, "sname": "2026 秋",
                     "startDate": 20_000i64 * 86_400_000 - zone * 1000,
                     "endDate": 20_110i64 * 86_400_000 - zone * 1000},
                ],
            },
            "summaryData": {"semesterValidDis": 51000},
            "zoneOffsetSeconds": zone,
            "nowMillis": 20_050i64 * 86_400_000 - zone * 1000,
        });
        let answer: Value = serde_json::from_str(&semester_card(&request.to_string())).unwrap();
        assert_eq!(answer["window"]["startDay"], 20_000);
        assert_eq!(answer["window"]["endDay"], 20_110);
        assert_eq!(answer["window"]["fraction"], json!(50.0 / 110.0));
    }

    #[test]
    fn the_semester_card_uses_v41_dates_when_home_has_no_semester_info() {
        let request = json!({
            "homePageData": {"semesterInfoModel": {"sid": 9617}},
            "personalData": {"sid": 9617, "sname": "2026 秋",
                             "startDate": 20_000i64 * 86_400_000, "endDate": 20_110i64 * 86_400_000},
            "summaryData": {"semesterValidDis": 51000},
            "zoneOffsetSeconds": 0,
            "nowMillis": 20_050i64 * 86_400_000,
        });
        let answer: Value = serde_json::from_str(&semester_card(&request.to_string())).unwrap();
        assert_eq!(answer["window"]["startDay"], 20_000);
        assert_eq!(answer["window"]["endDay"], 20_110);
    }

    #[test]
    fn the_semester_card_prefers_the_mod_season_over_the_official_dates() {
        let request = json!({
            "homePageData": {
                "semesterInfoModel": {"sid": 9617},
                "semesterInfo": [
                    {"sid": 9617, "startDate": 1_000_000_000_000i64, "endDate": 2_000_000_000_000i64},
                ],
            },
            "summaryData": {"semesterValidDis": 51000},
            "mod": r#"{"policy":{"distanceBandBySex":[[500,3000],[500,3000]],"semesterWindows":[["2026-09-15","2026-12-27"]]}}"#,
            "sex": 1, "zoneOffsetSeconds": 28800,
            "nowMillis": 1_760_000_000_000i64,
        });
        let answer: Value = serde_json::from_str(&semester_card(&request.to_string())).unwrap();
        assert_eq!(
            answer["window"]["startDay"],
            credited::date_string_to_day("2026-09-15").unwrap(),
        );
        assert_eq!(
            answer["window"]["endDay"],
            credited::date_string_to_day("2026-12-27").unwrap(),
        );
    }

    #[test]
    fn the_teacher_table_maps_the_rows_and_finds_the_binding() {
        // The RemoteTeacherRepositoryTest fixture: myClass wins over the first class, the tags
        // carry every class name in server order.
        let data = json!({
            "quitClass": 0,
            "semesterName": "2026-2027 学年第一学期",
            "teacherResModels": [
                {
                    "mid": 9001, "teacherName": "林知夏", "campusId": "C-01", "myTeacher": true,
                    "classResModels": [
                        {"cid": 401, "className": "2024 级体育 1 班", "studentCount": 42, "maxStudent": 50, "myClass": true},
                        {"cid": 402, "className": "2024 级体育 2 班", "studentCount": 38, "maxStudent": 50, "myClass": false},
                    ],
                },
            ],
        });
        let answer: Value = serde_json::from_str(&teacher_list(&json!({ "data": data }).to_string())).unwrap();
        let lin = &answer["teachers"][0];
        assert_eq!(lin["id"], "api-9001");
        assert_eq!(lin["name"], "林知夏");
        assert_eq!(lin["staffNo"], "C-01");
        assert_eq!(lin["teacherMid"], 9001);
        assert_eq!(lin["classId"], 401, "the myClass row is the binding target");
        assert_eq!(lin["className"], "2024 级体育 1 班");
        assert_eq!(lin["tags"], json!(["2024 级体育 1 班", "2024 级体育 2 班"]));
        assert_eq!(lin["isBound"], true);
        assert_eq!(answer["boundTeacher"], "api-9001");
        assert_eq!(answer["quitClass"], false);
        assert_eq!(answer["semesterName"], "2026-2027 学年第一学期");
    }

    #[test]
    fn the_teacher_table_drops_unusable_rows_and_keeps_document_order() {
        let data = json!({
            "teacherResModels": [
                {"mid": 0, "teacherName": "没有 id"},
                {"mid": 9003, "teacherName": ""},
                {"mid": 9004, "teacherName": "苏遥"},
                {"mid": 9004, "teacherName": "苏遥重复"},
            ],
        });
        let answer: Value = serde_json::from_str(&teacher_list(&json!({ "data": data }).to_string())).unwrap();
        let teachers = answer["teachers"].as_array().unwrap();
        assert_eq!(teachers.len(), 1, "mid=0, blank name and the duplicate collapse");
        assert_eq!(teachers[0]["name"], "苏遥", "first row wins the dedupe, like distinctBy");
    }

    #[test]
    fn the_teacher_table_survives_the_bound_row_shape_change() {
        // The bound teacher's rows keep only the myClass class and the counts turn null
        // (知识库 §老师与选课). Defaults hold where the wire carries nothing.
        let data = json!({
            "teacherResModels": [
                {"mid": 9002, "teacherName": "周衍", "myTeacher": true,
                 "classResModels": [{"cid": 501, "className": "体能训练中心", "myClass": true,
                                     "maxStudent": null, "studentCount": null}]},
                {"mid": 7001, "teacherName": "陈默"},
            ],
        });
        let answer: Value = serde_json::from_str(&teacher_list(&json!({ "data": data }).to_string())).unwrap();
        let teachers = answer["teachers"].as_array().unwrap();
        assert_eq!(teachers[0]["classId"], 501);
        assert_eq!(teachers[0]["classes"][0]["maxStudent"], serde_json::Value::Null, "null stays null");
        assert_eq!(teachers[0]["classes"][0]["studentCount"], serde_json::Value::Null);
        assert_eq!(teachers[1]["className"], "未提供课程", "no classes → the constant");
        assert!(teachers[1]["classId"].is_null());
        assert!(teachers[1]["staffNo"].is_null());
        assert_eq!(answer["boundTeacher"], "api-9002");
    }

    #[test]
    fn the_teacher_table_reads_the_quit_semester_and_refuses_malformed_input() {
        // The captured quit-semester read: quitClass=1, no myTeacher anywhere, no bound teacher.
        let data = json!({
            "quitClass": 1,
            "semesterName": "2026-2027-1",
            "teacherResModels": [
                {"mid": 9001, "teacherName": "林知夏", "myTeacher": false,
                 "classResModels": [{"cid": 401, "className": "田径", "myClass": false}]},
            ],
        });
        let answer: Value = serde_json::from_str(&teacher_list(&json!({ "data": data }).to_string())).unwrap();
        assert_eq!(answer["quitClass"], true);
        assert_eq!(answer["boundTeacher"], serde_json::Value::Null, "every row false → nothing bound");
        assert_eq!(answer["teachers"][0]["isBound"], false);

        let answer: Value = serde_json::from_str(&teacher_list(&json!({}).to_string())).unwrap();
        assert_eq!(answer["error"], "missing data");
        let answer: Value = serde_json::from_str(&teacher_list(&json!({ "data": [] }).to_string())).unwrap();
        assert_eq!(answer["error"], "data is not an object");
    }
}
