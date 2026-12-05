/*

    d = { r: 0 o: 1 y: 2 g: 3 b: 4 v: 5 }
    roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ^ initial robot position

    t = 1
    d = { r: 5 o: 0 y: 1 g: 2 b: 3 v: 4 }
    roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
     ^ robot travels distance 1 to next orange waypoint

    t = 4
    d = { r: 2 o: 3 y: 4 g: 5 b: 0 v: 1 }
    roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        ^ robot travels distance 3 to next blue waypoint

    main idea: t += d[i] -> rotate d right by d[i]

*/

use std::collections::HashMap;

fn main() {

    // idea:
    //  - total += d[x]
    //  - d[i] = (d[i] - d[x]) % 6

    let mut dist: HashMap<char, i32>  = HashMap::new();
    dist.insert('r', 6);
    dist.insert('o', 1);
    dist.insert('y', 2);
    dist.insert('g', 3);
    dist.insert('b', 4);
    dist.insert('v', 5);

    let input = include_str!("input.txt");
    let mut t = 0;

    for c in input.chars() {
        let amt = *dist.get(&c).expect("unknown color");
        t = t + amt;
        
        // update with new distances
        for (key, val) in dist.iter_mut() {
            if *key == c {
                *val = 6;
            } else {
                *val = (*val - amt).rem_euclid(6);
            }
        }

        // println!("processing {c}, add to total {amt}, new total {t}");

    }

    println!("res: {t}");

    // part 1 complete

    // for part 2, count freqs of avail chars and greedily choose best
    // reinitialize dist
    dist.insert('r', 6);
    dist.insert('o', 1);
    dist.insert('y', 2);
    dist.insert('g', 3);
    dist.insert('b', 4);
    dist.insert('v', 5);

    // let sample = "rybryb";
    let size = input.len();

    let mut freqs: HashMap<char, i32> = HashMap::new();

    for c in input.chars() {
        let count = freqs.entry(c).or_insert(0);
        *count += 1;
    }

    let mut i = 0;
    let mut t = 0;
    while i < size {
        let mut best_dist = -1;
        let mut best_key: Option<char> = None;

        // pick best dist from avail freqs
        for (&key, &val) in freqs.iter() {
            if val <= 0 {
                continue
            }

            let d = *dist.get(&key).expect("unkown color");
            if d > best_dist {
                best_dist = d;
                best_key = Some(key);
            }
        }

        // commit to best value: decrement freq, add to total
        let key = best_key.expect("no colors");

        *freqs.get_mut(&key).unwrap() -= 1;
        t += best_dist; 

        // update distances again
        for (color, val) in dist.iter_mut() {
            if *color == key {
                *val = 6;
            } else {
                *val = (*val - best_dist).rem_euclid(6);
            }
        }

        i += 1;
    }

    println!("res 2: {t}");

}