use std::collections::BTreeMap;

use petgraph::{algo::astar, graph::UnGraph};
use winnow::{
    Parser as _, Result,
    ascii::{dec_uint, newline},
    combinator::{separated, separated_pair},
};

use crate::days::Day;

fn parse_line(input: &mut &str) -> Result<(usize, Vec<usize>)> {
    separated_pair(dec_uint, '-', separated(1.., dec_uint::<_, usize, _>, ',')).parse_next(input)
}

pub struct Day06;

impl Day for Day06 {
    type Input = UnGraph<usize, ()>;

    fn parser(input: &mut &str) -> Result<Self::Input> {
        let mut mapping = BTreeMap::new();
        let mut graph = UnGraph::new_undirected();
        let lines: Vec<_> = separated(1.., parse_line, newline).parse_next(input)?;
        for (orig, right) in lines {
            let orig_node = *mapping.entry(orig).or_insert_with(|| graph.add_node(orig));
            mapping.insert(orig, orig_node);
            for dest in right {
                let dest_node = *mapping.entry(dest).or_insert_with(|| graph.add_node(dest));
                graph.add_edge(orig_node, dest_node, ());
            }
        }
        Ok(graph)
    }

    type Output1 = usize;

    fn part_1(graph: &Self::Input) -> Self::Output1 {
        let mut corners = Vec::new();
        for node in graph.node_indices() {
            let cardinality = graph.neighbors(node).count();
            if cardinality == 2 {
                corners.push(node);
            }
        }
        'nodes: for node in graph.node_indices() {
            let cardinality = graph.neighbors(node).count();
            if cardinality < 4 {
                continue;
            }
            let mut dist = 0;
            for corner in &corners {
                let (corner_dist, _) = astar(graph, *corner, |n| n == node, |_| 1, |_| 0).unwrap();
                if dist == 0 {
                    dist = corner_dist;
                } else if dist != corner_dist {
                    continue 'nodes;
                }
            }
            return *graph.node_weight(node).unwrap();
        }
        0
    }

    type Output2 = usize;

    fn part_2(_input: &Self::Input) -> Self::Output2 {
        unimplemented!("part_2")
    }
}
