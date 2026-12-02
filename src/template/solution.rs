/// Declare the year and day and run both parts, or only the specified part.
#[macro_export]
macro_rules! solution {
    ($year:expr, $day:expr) => {
        $crate::solution!(@impl $year, $day, [part_one, 1] [part_two, 2]);
    };
    ($year:expr, $day:expr, 1) => {
        $crate::solution!(@impl $year, $day, [part_one, 1]);
    };
    ($year:expr, $day:expr, 2) => {
        $crate::solution!(@impl $year, $day, [part_two, 2]);
    };

    (@impl $year:expr, $day:expr, $( [$func:expr, $part:expr] )*) => {
        const YEAR: u16 = $year;
        const DAY: $crate::template::Day = $crate::day!($day);

        #[cfg(feature = "dhat-heap")]
        #[global_allocator]
        static ALLOC: dhat::Alloc = dhat::Alloc;

        fn main() -> std::io::Result<()> {
            let input = $crate::template::read_file("inputs", YEAR, DAY)?;
            $( $crate::template::runner::run_part($func, &input, YEAR, DAY, $part); )*
            Ok(())
        }
    };
}
