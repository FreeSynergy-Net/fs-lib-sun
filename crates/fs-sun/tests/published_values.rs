//! The adapter against PUBLISHED values: US Naval Observatory, Astronomical Applications Department, "Complete Sun
//! and Moon Data for One Day" (`https://aa.usno.navy.mil/api/rstt/oneday?date=<date>&coords=<lat,lon>&tz=<offset>`,
//! API 4.0.1, read 15.12.2026). The USNO gives minutes in local standard time with the offset `tz` we asked for; we
//! turn the local minutes into UTC here. A minute value is cut or rounded to the minute, so the tolerance is 60 s.
//! The USNO uses the same conventions as the crate: rise/set at -50', civil twilight at -6°.
//!
//! The local day is passed as `SunWindow::between(local midnight, next local midnight)`: the lib itself does no zone
//! math. The last rows are days with a clock change (23 and 25 hours) and a refused length.

use fs_kernel_types::{GeoPoint, Utc};
use fs_sun::{
    Horizon, HorizonName, SolarPositioning, SunCode, SunEvent, SunQuery, SunSource, SunTimes,
    SunWindow, WindowBounds,
};

const TOLERANCE_MS: i64 = 60_000;

fn utc(text: &str) -> Utc {
    Utc::parse(text).expect("a valid instant")
}

fn day(start: &str) -> SunWindow {
    let start = utc(start);
    SunWindow::between(start, Utc::from_millis(start.millis() + 24 * 3_600_000)).unwrap()
}

fn times(lat: f64, lon: f64, window_start: &str) -> SunTimes {
    let point = GeoPoint::from_lat_lon(lat, lon).expect("a point");
    let query = SunQuery::new(point, day(window_start));
    SolarPositioning.times(&query).expect("an answer")
}

fn near(event: SunEvent, expected: &str) -> bool {
    match event {
        SunEvent::At(at) => (at.millis() - utc(expected).millis()).abs() <= TOLERANCE_MS,
        _ => false,
    }
}

fn civil(times: &SunTimes) -> (SunEvent, SunEvent) {
    let name = HorizonName::new("civil").expect("a name");
    let twilight = times.twilight(&name).expect("civil was asked for");
    (twilight.dawn, twilight.dusk)
}

/// What the USNO publishes for one place and day, as UTC instants.
struct Published {
    civil_begin: &'static str,
    rise: &'static str,
    noon: &'static str,
    set: &'static str,
    civil_end: &'static str,
}

/// True when every published value is met; the mutant tests below feed it wrong answers.
fn matches(times: &SunTimes, published: &Published) -> bool {
    let (dawn, dusk) = civil(times);
    near(dawn, published.civil_begin)
        && near(times.sunrise(), published.rise)
        && near(times.solar_noon(), published.noon)
        && near(times.sunset(), published.set)
        && near(dusk, published.civil_end)
}

// USNO, Greenwich (51.4769 N, 0.0005 W), 2026-03-20, tz 0: Begin Civil Twilight 05:30, Rise 06:03,
// Upper Transit 12:07, Set 18:13, End Civil Twilight 18:46.
const GREENWICH: Published = Published {
    civil_begin: "2026-03-20T05:30:00Z",
    rise: "2026-03-20T06:03:00Z",
    noon: "2026-03-20T12:07:00Z",
    set: "2026-03-20T18:13:00Z",
    civil_end: "2026-03-20T18:46:00Z",
};

// USNO, Sydney (33.8688 S, 151.2093 E), 2026-09-23, tz +10: 05:19, Rise 05:44, Transit 11:48, Set 17:52, 18:17 local.
const SYDNEY: Published = Published {
    civil_begin: "2026-09-22T19:19:00Z",
    rise: "2026-09-22T19:44:00Z",
    noon: "2026-09-23T01:48:00Z",
    set: "2026-09-23T07:52:00Z",
    civil_end: "2026-09-23T08:17:00Z",
};

// USNO, Suva (18.1416 S, 178.4419 E, near the 180 meridian), 2026-06-21, tz +12: 06:13, Rise 06:37,
// Transit 12:08, Set 17:39, 18:03 local. The local day begins on the previous UTC day: the date-line case.
const SUVA: Published = Published {
    civil_begin: "2026-06-20T18:13:00Z",
    rise: "2026-06-20T18:37:00Z",
    noon: "2026-06-21T00:08:00Z",
    set: "2026-06-21T05:39:00Z",
    civil_end: "2026-06-21T06:03:00Z",
};

// USNO, Anadyr area (64.7337 N, 177.5155 E), 2026-12-21, tz +12: 08:50, Rise 10:15, Transit 12:08, Set 14:01,
// 15:25 local. A short polar-edge day on the far side of the date line.
const ANADYR: Published = Published {
    civil_begin: "2026-12-20T20:50:00Z",
    rise: "2026-12-20T22:15:00Z",
    noon: "2026-12-21T00:08:00Z",
    set: "2026-12-21T02:01:00Z",
    civil_end: "2026-12-21T03:25:00Z",
};

fn greenwich() -> SunTimes {
    times(51.4769, -0.0005, "2026-03-20T00:00:00Z")
}
fn sydney() -> SunTimes {
    times(-33.8688, 151.2093, "2026-09-22T14:00:00Z")
}
fn suva() -> SunTimes {
    times(-18.1416, 178.4419, "2026-06-20T12:00:00Z")
}
fn anadyr() -> SunTimes {
    times(64.7337, 177.5155, "2026-12-20T12:00:00Z")
}

#[test]
fn greenwich_at_the_equinox() {
    assert!(matches(&greenwich(), &GREENWICH));
}

#[test]
fn sydney_in_the_southern_spring() {
    assert!(matches(&sydney(), &SYDNEY));
}

#[test]
fn suva_near_the_date_line() {
    assert!(matches(&suva(), &SUVA));
}

#[test]
fn anadyr_across_the_date_line_in_winter() {
    assert!(matches(&anadyr(), &ANADYR));
}

#[test]
fn instants_are_whole_seconds() {
    for t in [greenwich(), sydney(), suva(), anadyr()] {
        for event in [t.sunrise(), t.sunset(), t.solar_noon()] {
            let SunEvent::At(at) = event else {
                panic!("no polar place here")
            };
            assert_eq!(at.millis() % 1_000, 0);
        }
    }
}

// USNO, Tromso (69.6496 N, 18.956 E), 2026-12-21, tz +1: Sun "continuously below the Horizon"; Begin Civil
// Twilight 09:31, End Civil Twilight 13:53 (local) = 08:31Z and 12:53Z. Local day = from 2026-12-20T23:00Z.
#[test]
fn tromso_polar_night() {
    let t = times(69.6496, 18.956, "2026-12-20T23:00:00Z");
    assert_eq!(t.sunrise(), SunEvent::Never);
    assert_eq!(t.sunset(), SunEvent::Never);
    let (dawn, dusk) = civil(&t);
    assert!(near(dawn, "2026-12-21T08:31:00Z"));
    assert!(near(dusk, "2026-12-21T12:53:00Z"));
    let nautical = t.twilight(&HorizonName::new("nautical").unwrap()).unwrap();
    assert!(matches!(nautical.dawn, SunEvent::At(_)));
    // The transit still exists in the dark: between dawn and dusk.
    let SunEvent::At(noon) = t.solar_noon() else {
        panic!("a transit exists")
    };
    assert!(utc("2026-12-21T08:31:00Z") < noon && noon < utc("2026-12-21T12:53:00Z"));
}

// USNO, Tromso, 2026-06-21, tz +2: "continuously above the Horizon" and "above the Twilight Limit";
// Upper Transit 12:46 local = 10:46Z. Local day = from 2026-06-20T22:00Z.
#[test]
fn tromso_midnight_sun() {
    let t = times(69.6496, 18.956, "2026-06-20T22:00:00Z");
    assert_eq!(t.sunrise(), SunEvent::Always);
    assert_eq!(t.sunset(), SunEvent::Always);
    for twilight in t.twilights() {
        assert_eq!(twilight.dawn, SunEvent::Always);
        assert_eq!(twilight.dusk, SunEvent::Always);
    }
    assert!(near(t.solar_noon(), "2026-06-21T10:46:00Z"));
}

// Mutants by hand: a wrong answer must fail the same check the real answer passes.
#[test]
fn mutant_swapped_sunrise_and_sunset_fails() {
    let real = greenwich();
    let swapped = SunTimes::new(
        real.window(),
        real.sunset(),
        real.sunrise(),
        real.solar_noon(),
        real.twilights().to_vec(),
    );
    assert!(matches(&real, &GREENWICH));
    assert!(!matches(&swapped, &GREENWICH));
}

#[test]
fn mutant_swapped_dawn_and_dusk_fails() {
    let real = suva();
    let mut twilights = real.twilights().to_vec();
    for t in &mut twilights {
        std::mem::swap(&mut t.dawn, &mut t.dusk);
    }
    let mutant = SunTimes::new(
        real.window(),
        real.sunrise(),
        real.sunset(),
        real.solar_noon(),
        twilights,
    );
    assert!(matches(&real, &SUVA));
    assert!(!matches(&mutant, &SUVA));
}

#[test]
fn mutant_polar_answers_swapped_fail() {
    let night = times(69.6496, 18.956, "2026-12-20T23:00:00Z");
    assert_eq!(night.sunrise(), SunEvent::Never);
    assert_ne!(night.sunrise(), SunEvent::Always);
    let day = times(69.6496, 18.956, "2026-06-20T22:00:00Z");
    assert_ne!(day.sunrise(), SunEvent::Never);
}

#[test]
fn a_custom_horizon_is_data() {
    use fs_kernel_types::{Decimal, Measure, UnitRef};
    let angle = Measure::new(
        Decimal::parse("-18").unwrap(),
        UnitRef::ucum("deg").unwrap(),
    );
    let fajr = Horizon::custom(HorizonName::new("fajr-18").unwrap(), angle).unwrap();
    let point = GeoPoint::from_lat_lon(51.4769, -0.0005).unwrap();
    let mut query = SunQuery::new(point, day("2026-03-20T00:00:00Z"));
    query.horizons = vec![fajr];
    let t = SolarPositioning.times(&query).unwrap();
    let name = HorizonName::new("fajr-18").unwrap();
    let custom = t.twilight(&name).expect("asked for");
    // The same angle as the well-known `astronomical`: the same instant.
    let astro = SolarPositioning
        .times(&SunQuery::new(point, day("2026-03-20T00:00:00Z")))
        .unwrap();
    let well_known = astro
        .twilight(&HorizonName::new("astronomical").unwrap())
        .unwrap();
    assert_eq!(custom.dawn, well_known.dawn);
}

fn between(start: &str, end: &str) -> Result<SunWindow, fs_kernel_types::coded::Coded<SunCode>> {
    SunWindow::between(utc(start), utc(end))
}

fn london(window: SunWindow) -> SunTimes {
    let point = GeoPoint::from_lat_lon(51.5072, -0.1276).unwrap();
    SolarPositioning
        .times(&SunQuery::new(point, window))
        .expect("an answer")
}

// USNO, London (51.5072 N, 0.1276 W), 2026-10-25, tz 0 (UTC): Begin Civil Twilight 06:07, Rise 06:42,
// Upper Transit 11:45, Set 16:47, End Civil Twilight 17:21. The clocks go back that night: the local day is 25 h,
// from 2026-10-24T23:00Z to 2026-10-26T00:00Z (local midnights of BST and GMT).
#[test]
fn a_25_hour_day() {
    let window = between("2026-10-24T23:00:00Z", "2026-10-26T00:00:00Z").unwrap();
    let t = london(window);
    assert!(matches(
        &t,
        &Published {
            civil_begin: "2026-10-25T06:07:00Z",
            rise: "2026-10-25T06:42:00Z",
            noon: "2026-10-25T11:45:00Z",
            set: "2026-10-25T16:47:00Z",
            civil_end: "2026-10-25T17:21:00Z",
        }
    ));
}

// USNO, London, 2026-03-29, tz 0 (UTC): Begin Civil Twilight 05:09, Rise 05:43, Upper Transit 12:05, Set 18:29,
// End Civil Twilight 19:02. The clocks go forward: a 23 h day. The window here is cut so that it ENDS six minutes
// after the sunset (18:35Z): the event near the edge must still be found, and the dusk after the edge must not.
#[test]
fn a_23_hour_day_with_the_sunset_at_its_edge() {
    let window = between("2026-03-28T19:35:00Z", "2026-03-29T18:35:00Z").unwrap();
    let t = london(window);
    assert!(near(t.sunrise(), "2026-03-29T05:43:00Z"));
    assert!(near(t.solar_noon(), "2026-03-29T12:05:00Z"));
    assert!(near(t.sunset(), "2026-03-29T18:29:00Z"));
    // Civil dusk (19:02Z) lies after the edge: not in this window.
    let (_, dusk) = civil(&t);
    assert_eq!(dusk, SunEvent::Never);
}

#[test]
fn a_length_outside_the_bounds_is_refused() {
    let refused = |end: &str| between("2026-03-29T00:00:00Z", end).unwrap_err().code();
    assert_eq!(refused("2026-03-29T19:59:00Z"), SunCode::WindowLength);
    assert_eq!(refused("2026-03-30T02:01:00Z"), SunCode::WindowLength);
    assert_eq!(refused("2026-03-28T00:00:00Z"), SunCode::WindowLength);
    // The bounds are the edges: 20 h and 26 h are allowed.
    assert!(between("2026-03-29T00:00:00Z", "2026-03-29T20:00:00Z").is_ok());
    assert!(between("2026-03-29T00:00:00Z", "2026-03-30T02:00:00Z").is_ok());
    // Other bounds are data.
    let wide = WindowBounds {
        min_hours: 1,
        max_hours: 48,
    };
    assert!(
        SunWindow::between_within(
            utc("2026-03-29T00:00:00Z"),
            utc("2026-03-29T05:00:00Z"),
            &wide
        )
        .is_ok()
    );
}
