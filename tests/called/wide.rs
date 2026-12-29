// Every kind of value, there and back.
use wide::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ann = Email::new("ann@x.org".into())?;
    let leaf = Tree { name: "leaf".into(), below: vec![], first: None };
    let all = All {
        yes: true,
        whole: i64::MIN,
        exact: "-0.1234567890123456789012345678901234".into(),
        near: 1.0 / 3.0,
        small: Small { a: -128, b: -32768, c: i32::MIN, d: 255, e: 65535, f: u32::MAX, g: u64::MAX, h: 0.1 },
        words: "\u{feff}a\0b 👍".into(),
        raw: vec![0, 255],
        email: ann.clone(),
        maybe_email: Some(ann.clone()),
        color: Color::Blue,
        shape: Shape::Both { one: Box::new(Shape::Circle { at: Point { x: 0.1, y: -0.0 }, size: 1e300 }), default: Box::new(Shape::Nowhere) },
        span: Some(Span::new(-1, 1)?),
        tree: Tree { name: "root".into(), below: vec![leaf.clone(), leaf.clone()], first: Some(Box::new(leaf)) },
        days: vec![("2027-01-05".into(), 1), ("0001-01-01".into(), 2)],
        colors: vec![Color::Green, Color::Red],
        by_color: vec![(Color::Red, vec!["".into(), "x".into()])],
        maybe: vec![Some(5), None, Some(0)],
        at: "2027-01-05T09:30:00.5Z".into(),
        noon: "09:30:00".into(),
        long: "0.5".into(),
        weekday: Some(Weekday::Friday),
        page: PageEmail { items: vec![ann.clone()], next: Some(5) },
    };
    assert_eq!(same(&all)?, all);
    let bare = All { maybe_email: None, span: None, weekday: None, near: f64::NEG_INFINITY, ..all.clone() };
    assert_eq!(same(&bare)?, bare);
    assert!(same(&All { near: f64::NAN, ..all.clone() })?.near.is_nan());

    let why = Email::new("nobody".into()).unwrap_err();
    assert_eq!(why.to_string(), "An address has an @ in it.");
    assert_eq!(mail(&Email("nobody".into())).unwrap_err(), EmailHasAt::new());
    assert_eq!(mail(&ann)?, "ann@x.org");
    assert_eq!(Span::new(2, 1).unwrap_err().to_string(), "A span ends after it starts.");
    assert!(matches!(same(&All { span: Some(Span { first: 2, last: 1 }), ..all }), Err(SameError::SpanInOrder(_))));
    assert_eq!(*START, Span { first: 1, last: 9 });
    let nowhere = || Box::new(Shape::Nowhere);
    assert_eq!(*SHAPES, [Shape::Nowhere, Shape::Circle { at: Point { x: 0.5, y: -1.0 }, size: 2.0 }, Shape::Path { points: vec![], kind: Color::Blue }, Shape::Both { one: nowhere(), default: nowhere() }]);
    assert_eq!(*AGES, [("Ann".to_string(), Some(41)), ("Bo\"b".to_string(), None)]);
    println!("all is well");
    Ok(())
}
