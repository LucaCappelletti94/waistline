//! The same large recursive enum with core's derives and with waistline's.

macro_rules! large_enum {
    ($name:ident, $($derive:tt)*) => {
        #[derive($($derive)*)]
        pub enum $name {
            Leaf(String),
            Number(u64),
            Pair(String, Vec<u32>),
            Node { label: String, children: Vec<$name> },
            Boxed(Box<$name>),
            Named { name: String, aliases: Vec<String>, weight: u64 },
            Optional(Option<Box<$name>>, Option<String>),
            Table { columns: Vec<String>, rows: Vec<Vec<String>> },
            Call { function: String, arguments: Vec<$name>, distinct: bool },
            Range { low: Box<$name>, high: Box<$name>, inclusive: bool },
            Text(String, String, String),
            Empty,
        }
    };
}

large_enum!(CoreLarge, Clone, PartialEq, Eq, PartialOrd, Ord, Debug);
large_enum!(
    WaistlineLarge,
    waistline::Clone,
    waistline::PartialEq,
    Eq,
    waistline::PartialOrd,
    waistline::Ord,
    waistline::Debug
);
