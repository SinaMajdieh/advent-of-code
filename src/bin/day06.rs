use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry},
    time::Instant,
};

type Id = u32;
type Point = (i64, i64);
type Graph = HashMap<Id, HashSet<Id>>;

/// Parses an undirected graph from the input.
fn parse(input: &str) -> Graph {
    let mut graph = Graph::new();

    for line in input.lines() {
        let (a, neighbors) = line.split_once('-').unwrap();
        let a = a.parse().unwrap();

        for b in neighbors.split(',').map(|s| s.parse().unwrap()) {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }

    graph
}

/// Returns the shortest distance from the nearest source to every reachable node.
fn bfs(graph: &Graph, sources: impl IntoIterator<Item = Id>) -> HashMap<Id, i64> {
    let mut dist: HashMap<Id, i64> = sources.into_iter().map(|id| (id, 0)).collect();

    let mut queue: VecDeque<Id> = dist.keys().copied().collect();

    while let Some(id) = queue.pop_front() {
        let next_dist = dist[&id] + 1;

        for &next in &graph[&id] {
            if let Entry::Vacant(entry) = dist.entry(next) {
                entry.insert(next_dist);
                queue.push_back(next);
            }
        }
    }

    dist
}

/// Finds the node farthest from the boundary.
fn center(graph: &Graph) -> Id {
    let boundary = graph
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() < 4).then_some(id));

    let (&id, _) = bfs(graph, boundary)
        .iter()
        .max_by_key(|&(_, &d)| d)
        .unwrap();

    id
}

/// Assigns coordinates using distances from two adjacent corners.
fn layout(graph: &Graph) -> HashMap<Id, Point> {
    let side = graph.len().isqrt() as i64;

    let mut corners = graph
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id));

    let a = corners.next().unwrap();
    let from_a = bfs(graph, [a]);

    let b = corners.find(|&id| from_a[&id] == side - 1).unwrap();
    let from_b = bfs(graph, [b]);

    from_a
        .into_iter()
        .map(|(id, da)| {
            let db = from_b[&id];
            let x = (da - db + side - 1) / 2;
            (id, (x, da - x))
        })
        .collect()
}

/// Generates all eight symmetries of a square.
fn orientations() -> impl Iterator<Item = impl Fn(Point) -> Point> {
    (0..8).map(|bits| {
        let swap = bits & 1 != 0;
        let flip_x = bits & 2 != 0;
        let flip_y = bits & 4 != 0;

        move |(x, y): Point| {
            let (x, y) = if swap { (y, x) } else { (x, y) };
            (if flip_x { -x } else { x }, if flip_y { -y } else { y })
        }
    })
}

/// Finds the orientation and translation matching all three anchors.
fn locate(graph: &Graph, anchors: &[(Id, Point)], query: Id) -> Option<Point> {
    let pos = layout(graph);
    let (first, target) = anchors[0];

    orientations().find_map(|orient| {
        let (px, py) = orient(pos[&first]);
        let (tx, ty) = target;
        let (dx, dy) = (tx - px, ty - py);

        let place = |id| {
            let (x, y) = orient(pos[&id]);
            (x + dx, y + dy)
        };

        anchors
            .iter()
            .all(|&(id, target)| place(id) == target)
            .then_some(place(query))
    })
}

fn main() {
    let input = advent_of_code_2026::input(6).expect("reading the input failed");

    let graph = parse(&input);

    let start = Instant::now();
    println!("part 1: {} ({:?})", center(&graph), start.elapsed());

    let start = Instant::now();
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = locate(&graph, &anchors, 2026).expect("no orientation fits");
    println!("part 2: {x},{y} ({:?})", start.elapsed());
}
