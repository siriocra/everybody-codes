pub fn part1(input:String) -> String {
    String::from("Done")
}

mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(String::from("Done")), "Done");
    }
}