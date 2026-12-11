use std::ops;

#[derive(Default, Copy, Clone, Debug, PartialEq)]
enum Waypoint {
    #[default]
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}
use Waypoint::*;

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("hell no"),
        }
    }
}

// looks cool
impl ops::Shr for Waypoint {
    type Output = i32;
    fn shr(self, rhs: Self) -> Self::Output {
        if self == rhs {
            return 6;
        }
        (rhs as i32 - self as i32).rem_euclid(6)
    }
}

fn parse(input: &str) -> Vec<Waypoint> {
    input
        .trim()
        .chars()
        .map(From::from)
        .collect::<Vec<Waypoint>>()
}

#[inline]
pub fn part1(input: &str) -> i32 {
    let waypoints = parse(input);
    let mut last = Waypoint::default();
    let mut acc = 0;
    for w in waypoints {
        acc += last >> w;
        last = w;
    }
    acc
}

#[inline]
pub fn part2(input: &str) -> i32 {
    let mut waypoints = parse(input);
    let mut last = Waypoint::default();
    let mut acc = 0;

    for _i in 0..waypoints.len() {
        let mut idx = 0;
        let mut largest = -1;

        for (i, w) in waypoints.iter().enumerate() {
            let dist = last >> *w;
            if dist == 6 {
                idx = i;
                largest = dist;
                break;
            }
            if dist > largest {
                largest = dist;
                idx = i;
            }
        }

        last = waypoints.remove(idx);
        acc += largest
    }

    acc
}

common::aoc_test!(16, 3225, 25, 5455);

#[cfg(test)]
mod part_1_samples {
    use super::*;

    #[test]
    fn roygbv() {
        assert_eq!(part1(include_str!("data/sample-input-roygbv.txt")), 11);
    }

    #[test]
    fn vbgyor() {
        assert_eq!(part1(include_str!("data/sample-input-vbgyor.txt")), 30);
    }

    #[test]
    fn vvvvvv() {
        assert_eq!(part1(include_str!("data/sample-input-vvvvvv.txt")), 35);
    }

    #[test]
    fn rybryb() {
        assert_eq!(part1(include_str!("data/sample-input-rybryb.txt")), 16);
    }

    #[test]
    fn vrvbvg() {
        assert_eq!(part1(include_str!("data/sample-input-vrvbvg.txt")), 21);
    }

    #[test]
    fn groovyyoyo() {
        assert_eq!(part1(include_str!("data/sample-input-groovyyoyo.txt")), 37);
    }

    #[test]
    fn roygbvroygbvroygbv() {
        assert_eq!(
            part1(include_str!("data/sample-input-roygbvroygbvroygbv.txt")),
            23
        );
    }
}

#[cfg(test)]
mod part_2_samples {
    use super::*;

    #[test]
    fn roygbv() {
        assert_eq!(part2(include_str!("data/sample-input-roygbv.txt")), 31);
    }

    #[test]
    fn vbgyor() {
        assert_eq!(part2(include_str!("data/sample-input-vbgyor.txt")), 31);
    }

    #[test]
    fn vvvvvv() {
        assert_eq!(part2(include_str!("data/sample-input-vvvvvv.txt")), 35);
    }

    #[test]
    fn rybryb() {
        assert_eq!(part2(include_str!("data/sample-input-rybryb.txt")), 32);
    }

    #[test]
    fn vrvbvg() {
        assert_eq!(part2(include_str!("data/sample-input-vrvbvg.txt")), 33);
    }

    #[test]
    fn groovyyoyo() {
        assert_eq!(part2(include_str!("data/sample-input-groovyyoyo.txt")), 55);
    }

    #[test]
    fn roygbvroygbvroygbv() {
        assert_eq!(
            part2(include_str!("data/sample-input-roygbvroygbvroygbv.txt")),
            103
        );
    }
}
