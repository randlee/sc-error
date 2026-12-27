//! The macros expand to full paths, so nothing at the call site can capture them.

/// No prelude, and local types with the names the expansions need.
#[no_implicit_prelude]
#[allow(
    dead_code,
    non_camel_case_types,
    reason = "the names exist only to shadow"
)]
mod bare {
    struct Option;
    struct Some;
    struct Result;
    struct i32;
    struct usize;
    struct str;
    struct bool;

    ::sc_error::error_codes! {
        classes { BARE = "Declared without a prelude." }
        pub enum Values;
        NAMES(f, error, value: i32, other: str) => BARE, Error, "{f} {error} {value} {other}", "";
        PLAIN(name) wire "BARE.PLAIN" => BARE, Error, "plain {name}", "";
        NUMBERS(a: i32, b: i64, c: u32, d: u64, e: usize, f: f64)
            => BARE, Warning, "{a} {b} {c} {d} {e} {f}", "", description = "numeric types", details { origin: "row" };
        TYPED(a: bool, b: str, c: ulid) => BARE, Warning, "{a} {b} {c}", "";
        VARIANT shares PLAIN => BARE, Error, "variant", "";
    }
    ::sc_error::error_group! {
        pub enum Bare covers ALL {
            Names = NAMES,
            Plain = PLAIN,
            Numbers = NUMBERS,
            Typed = TYPED,
        }
    }
}

#[deny(deprecated)]
mod old {
    sc_error::error_group! {
        /// A deprecated member, and a deprecated group, warn users only.
        #[deprecated]
        pub enum Old covers sc_error::standard::ALL {
            Internal = sc_error::standard::ERR_INTERNAL,
            #[deprecated]
            Argument = sc_error::standard::ERR_ARGUMENT,
            Io = sc_error::standard::ERR_IO,
            Usage = sc_error::standard::ERR_USAGE,
        }
    }
}

#[test]
fn both_macros_work_without_a_prelude_and_among_shadowing_names() {
    let numbers = bare::numbers(-1, -2, 3, 4, 5, 0.5);
    assert_eq!(numbers.to_string(), "-1 -2 3 4 5 0.5");
    assert_eq!(bare::Bare::of(&numbers), Some(bare::Bare::Numbers));
    let names = bare::names("a", "b", 3, "c");
    let values = bare::Values::of(&names).map(|values| values.to_string());
    assert_eq!(values.as_deref(), Some("a b 3 c"));
    let error = bare::typed(true, "x", sc_error::Ulid::from(0));
    assert_eq!(error.to_string(), "true x 00000000000000000000000000");
    assert_eq!(bare::Bare::of(&error), Some(bare::Bare::Typed));
    assert_eq!(bare::Bare::of(&bare::variant()), Some(bare::Bare::Plain));
    assert_eq!(bare::Bare::of_wire("BARE.PLAIN"), Some(bare::Bare::Plain));
}

#[test]
#[allow(deprecated, reason = "the test uses the deprecated group")]
fn a_deprecated_group_still_works() {
    let error = sc_error::Error::usage("x");
    assert_eq!(old::Old::of(&error), Some(old::Old::Usage));
}

#[allow(non_upper_case_globals, reason = "a class may have any name")]
mod alike {
    sc_error::error_codes! {
        classes { status, status_ }
        pub enum Alike;
        A(status: i32, status_: i32, status__: i32) => status, Error, "{status} {status_} {status__}", "";
        SLOT(slot: i32, slot_: i32) => status_, Error, "{slot} {slot_}", "";
    }
}

#[test]
fn a_renamed_variable_never_takes_the_name_of_another_parameter() {
    let error = alike::a(1, 2, 3);
    assert_eq!(error.to_string(), "1 2 3");
    let read = alike::Alike::of(&error).map(|value| value.to_string());
    assert_eq!(read.as_deref(), Some("1 2 3"));
    let error = alike::slot(4, 5);
    assert_eq!(error.to_string(), "4 5");
    let read = alike::Alike::of(&error).map(|value| value.to_string());
    assert_eq!(read.as_deref(), Some("4 5"));
}

#[allow(non_snake_case, reason = "a parameter may have any name")]
mod capitals {
    /// A constant of the user, next to the declaration.
    pub const LIMIT: i32 = 1;

    sc_error::error_codes! {
        classes { STORE }
        pub enum Capitals;
        FULL(ALL: i32, CLASSES, CATALOG: str) => STORE, Error, "{ALL} {CLASSES} {CATALOG}", "";
        OTHER(FULL: i32, OTHER: i32, STORE: i32, LIMIT: i32, TYPE: i32, type_: i32)
            => STORE, Error, "{FULL} {OTHER} {STORE} {LIMIT} {TYPE} {type_}", "";
    }
}

#[test]
fn a_parameter_may_have_the_name_of_a_constant() {
    assert_eq!(capitals::LIMIT, 1);
    let read = |error| capitals::Capitals::of(&error).map(|value| value.to_string());
    assert_eq!(read(capitals::full(1, "b", "c")).as_deref(), Some("1 b c"));
    let other = capitals::other(1, 2, 3, 4, 5, 6);
    assert_eq!(other.to_string(), "1 2 3 4 5 6");
    assert_eq!(read(other).as_deref(), Some("1 2 3 4 5 6"));
}
