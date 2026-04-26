pub mod format;

#[cfg(test)]
mod test {
    use crate::format;
    
    #[test]
    fn format_number_test() {
        let big_number = 123098123;
        assert_eq!(format::number(big_number, "_").as_str(), "123_098_123");

        let small_number = 1234;
        assert_eq!(format::number(small_number, ",").as_str(), "1,234");

        let minimum_number = 12;
        assert_eq!(format::number(minimum_number, "\'").as_str(), "12");

        assert_eq!(format::number(0, "").as_str(), "0");
    }
}