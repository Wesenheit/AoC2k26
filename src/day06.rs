use std::collections::{HashMap, VecDeque};

pub fn parse_input(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let (node, neighbors) = line.split_once('-').expect("row must contain '-'");
        let node: u32 = node.trim().parse().expect("node must be a number");
        let neighbors = neighbors
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.trim().parse::<u32>().expect("neighbor must be a number"))
            .collect();
        graph.insert(node, neighbors);
    }
    graph
}

pub fn _neighbor_stats(graph: &HashMap<u32, Vec<u32>>) -> (u64, u64, u64) {
    let mut sum = 0u64;
    let mut two = 0u64;
    let mut three = 0u64;
    for neighbors in graph.values() {
        let n = neighbors.len() as u64;
        sum += n;
        match n {
            2 => two += 1,
            3 => three += 1,
            _ => {}
        }
    }
    (sum, two, three)
}

pub fn symmetrize(graph: &HashMap<u32, Vec<u32>>) -> HashMap<u32, Vec<u32>> {
    let mut out: HashMap<u32, Vec<u32>> = HashMap::new();
    for (&u, neighbors) in graph {
        out.entry(u).or_default();
        for &v in neighbors {
            out.entry(u).or_default().push(v);
            out.entry(v).or_default().push(u);
        }
    }
    for neighbors in out.values_mut() {
        neighbors.sort_unstable();
        neighbors.dedup();
    }
    out
}

pub fn _degree_histogram(graph: &HashMap<u32, Vec<u32>>) -> Vec<(u64, u64)> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for neighbors in graph.values() {
        *counts.entry(neighbors.len() as u64).or_insert(0) += 1;
    }
    let mut hist: Vec<(u64, u64)> = counts.into_iter().collect();
    hist.sort_unstable();
    hist
}

fn multi_source_bfs(graph: &HashMap<u32, Vec<u32>>, sources: Vec<u32>) -> HashMap<u32, [u32; 4]> {
    let mut best: HashMap<u32, [u32; 4]> = HashMap::new();
    let mut queue: VecDeque<(u32, u32)> = VecDeque::new();

    for (i, &s) in sources.iter().enumerate() {
        let row = best.entry(s).or_insert([u32::MAX; 4]);
        row[i] = 0;
        queue.push_back((s, i as u32));
    }

    while let Some((node, org)) = queue.pop_front() {
        let d = best[&node][org as usize] + 1;
        for &v in &graph[&node] {
            let row = best.entry(v).or_insert([u32::MAX; 4]);
            if d < row[org as usize] {
                row[org as usize] = d;
                queue.push_back((v, org));
            }
        }
    }
    best
}

pub fn part1(input: &str) -> Option<i64> {
    let graph = parse_input(input);
    let sym = symmetrize(&graph);
    let mut edges: Vec<u32> = Vec::new();
    for (node, val) in &sym {
        if val.len() == 2 {
            edges.push(*node);
        }
    }
    assert_eq!(edges.len(), 4);
    let distances = multi_source_bfs(&sym, edges);

    for (node, row) in distances {
        if row[0] == row[1] && row[1] == row[2] && row[2] == row[3] {
            return Some(node as i64);
        }
    }
    None
}

pub fn part2(input: &str) -> Option<i64> {
    let _graph = parse_input(input);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "204-1268,1404,1093,579\n624-1531,841\n20-974\n";
        let graph = parse_input(input);
        assert_eq!(graph.len(), 3);
        assert_eq!(graph[&204], vec![1268, 1404, 1093, 579]);
        assert_eq!(graph[&624], vec![1531, 841]);
        assert_eq!(graph[&20], vec![974]);
    }
    #[test]
    fn test_symmetrize() {
        let graph = parse_input("1-2,3\n4-2\n");
        let sym = symmetrize(&graph);
        assert_eq!(sym[&1], vec![2, 3]);
        assert_eq!(sym[&2], vec![1, 4]);
        assert_eq!(sym[&3], vec![1]);
        assert_eq!(sym[&4], vec![2]);
    }
}
