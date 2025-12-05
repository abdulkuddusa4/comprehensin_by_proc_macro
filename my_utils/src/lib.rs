pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

use comp_macro::comp;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = comp![x for x in [1, 2, 3]];
    }
}
