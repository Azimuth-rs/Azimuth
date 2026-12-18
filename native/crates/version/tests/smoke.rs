use version::{GameFamily, GameVersion, VersionRange};

#[test]
fn parse_basic() {
    let v: GameVersion = "1.9".parse().unwrap();
    assert_eq!(v, GameVersion::new(1, 9));
    assert_eq!(v.to_string(), "1.9");
    assert!(v.is_mainline());
    assert!(!v.is_spinoff());
}

#[test]
fn parse_modern() {
    let v: GameVersion = "2.2091".parse().unwrap();
    assert_eq!(v.major(), 2);
    assert_eq!(v.minor(), 2091);
    assert_eq!(v.to_string(), "2.2091");
}

#[test]
fn parse_spinoff() {
    let v: GameVersion = "meltdown:2.2".parse().unwrap();
    assert_eq!(v.family(), GameFamily::Meltdown);
    assert_eq!(v.major(), 2);
    assert_eq!(v.minor(), 2);
    assert!(v.is_spinoff());
    assert_eq!(v.to_string(), "meltdown:2.2");
}

#[test]
fn ordering_mainline() {
    let a = GameVersion::new(1, 9);
    let b = GameVersion::new(2, 0);
    let c = GameVersion::new(2, 209);
    let d = GameVersion::new(2, 2091);
    assert!(a < b);
    assert!(b < c);
    assert!(c < d);
}

#[test]
fn range_contains() {
    let r = VersionRange::new(GameVersion::new(2, 0), GameVersion::new(2, 2091));
    assert!(r.contains(GameVersion::new(2, 0)));
    assert!(r.contains(GameVersion::new(2, 209)));
    assert!(r.contains(GameVersion::new(2, 2091)));
    assert!(!r.contains(GameVersion::new(1, 9)));
}

#[test]
fn parse_rejects_garbage() {
    assert!("not-a-version".parse::<GameVersion>().is_err());
    assert!("1".parse::<GameVersion>().is_err());
    assert!("".parse::<GameVersion>().is_err());
    assert!("nonsense:2.2".parse::<GameVersion>().is_err());
}

#[test]
fn binary_version_known() {
    assert_eq!(GameVersion::new(2, 1).binary_version().map(|b| b.get()), Some(27));
    assert_eq!(GameVersion::new(2, 2).binary_version().map(|b| b.get()), Some(47));
    assert_eq!(GameVersion::new(2, 2091).binary_version().map(|b| b.get()), Some(48));
    assert_eq!(GameVersion::new(1, 0).binary_version().map(|b| b.get()), None);
}
