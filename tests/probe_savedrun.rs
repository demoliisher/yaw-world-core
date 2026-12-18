use core::api::report::savedrun::{saved_run_input, RunContext, StoredRun};

#[test]
fn kotlin_encoded_shape_parses() {
    let run_json = serde_json::json!({
        "id": "gen-1",
        "startedAt": "2026-12-18T14:49:00",
        "endedAt": "2026-12-18T15:00:00",
        "startedAtEpochMillis": 1766042940000_i64,
        "calibratedStartEpochMillis": 1766042940000_i64,
        "stoppedAtEpochMillis": 1766043600000_i64,
        "durationMillis": 660000_i64,
        "distanceMeters": 8218,
        "checkpointsPassed": 5,
        "checkpointsTotal": 5,
        "coachName": "t",
        "zoneName": "z",
        "points": [
            {"lat": 22.47, "lng": 113.41, "t": 1766042940000_i64, "acc": 3.79, "alt": null, "seg": null, "rt": null, "lt": null, "rs": null, "sat": 48, "sd": null},
            {"lat": 22.4701, "lng": 113.4101, "t": 1766042990000_i64, "acc": 4.1, "alt": null, "seg": null, "rt": null, "lt": null, "rs": null, "sat": 48, "sd": null}
        ],
        "stepsPerTenSec": [{"stepsNum": 10, "beginTime": 0, "endTime": 10000, "flag": 0, "maxDiff": 0.0, "minDiff": 0.0, "avgDiff": 0.0, "state": 0, "queueNum": 1, "id": 1}],
        "speedPerTenSec": [{"distance": 30.0, "beginTime": 0, "endTime": 10000, "flag": 0, "state": 0, "queueNum": 1, "id": 1}],
        "totalSteps": 20,
        "unid": 14689178,
        "ownerUid": 14689178,
        "fivePoints": [],
        "geoFencesJson": "[]",
        "runAreaId": -1,
        "freedomElectronicFence": false,
        "sequential": false,
        "complete": true
    });
    let run: StoredRun = serde_json::from_value(run_json).expect("the stored document parses");
    println!("probe: points.len = {}", run.points.len());
    let ctx = RunContext {
        uuid: Some("test-uuid-1".into()),
        now_millis: Some(1766043600000),
        zone_offset_seconds: 8 * 3600,
        ..Default::default()
    };
    match saved_run_input(&run, &ctx) {
        Ok((input, _)) => println!("probe: ok, input doc bytes = {}", serde_json::to_string(&input).unwrap().len()),
        Err(e) => println!("probe: refused: {e}"),
    }
}
