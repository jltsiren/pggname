//! Algorithms for computing stable graph names.

use crate::Graph;

use gbz::GraphName;
use gbz::Orientation;

use sha2::Digest;

use std::fmt::Write;
use std::io::BufRead;

//-----------------------------------------------------------------------------

/// Builds a graph from the given GFA input.
///
/// If there is a stable name stored in GFA headers, returns it as well.
/// Returns an error if reading the input fails of if the GFA cannot be parsed.
/// Passes through errors from the graph methods.
///
/// # Examples
///
/// ```
/// use pggname::Graph;
/// use pggname::algorithms;
/// use pggname::graph::GraphInt;
/// use gbz::support;
/// use std::fs::OpenOptions;
/// use std::io::BufReader;
///
/// let filename = support::get_test_data("example.gfa");
/// let file = OpenOptions::new().read(true).open(&filename).unwrap();
/// let reader = BufReader::new(file);
/// let result = algorithms::parse_gfa::<GraphInt, _>(reader);
/// assert!(result.is_ok());
///
/// let (graph, name) = result.unwrap();
/// assert!(name.is_none()); // The example graph does not store a name.
/// let statistics = graph.statistics();
/// assert_eq!(statistics.node_count, 12);
/// assert_eq!(statistics.edge_count, 13);
/// assert_eq!(statistics.total_sequence_length, 12);
/// ```
pub fn parse_gfa<G: Graph, R: BufRead>(reader: R) -> Result<(G, Option<GraphName>), String> {
    let mut graph = G::new();
    let mut header_lines = Vec::new();
    for (i, line) in reader.split(b'\n').enumerate() {
        let mut line = line.map_err(|e| format!("Error reading GFA line {}: {}", i + 1, e))?;
        // Tolerate CRLF line endings (e.g. files checked out on Windows).
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        if line.is_empty() {
            continue;
        }
        if line[0] == b'H' {
            let line = String::from_utf8_lossy_owned(line);
            header_lines.push(line);
        } else if line[0] == b'S' {
            let fields: Vec<&[u8]> = line.split(|&c| c == b'\t').collect();
            if fields.len() < 3 {
                return Err(format!("Error parsing GFA line {}: not enough fields for a segment", i + 1));
            }
            graph.add_node(fields[1], fields[2])?;
        } else if line[0] == b'L' {
            let fields: Vec<&[u8]> = line.split(|&c| c == b'\t').collect();
            if fields.len() < 5 {
                return Err(format!("Error parsing GFA line {}: not enough fields for a link", i + 1));
            }
            let source_name = fields[1];
            let source_o = parse_orientation(fields[2])
                .map_err(|e| format!("Error parsing GFA line {}: {}", i + 1, e))?;
            let dest_name = fields[3];
            let dest_o = parse_orientation(fields[4])
                .map_err(|e| format!("Error parsing GFA line {}: {}", i + 1, e))?;
            graph.add_edge(source_name, source_o, dest_name, dest_o)?;
        }
    }
    graph.finalize()?;

    // Check if we can parse a `GraphName` from the header lines.
    // Fail silently, as we are going to recompute the name if we cannot find one.
    let name = GraphName::from_header_lines(&header_lines).unwrap_or_default();
    let name = if name.has_name() {
        Some(name)
    } else {
        None
    };

    Ok((graph, name))
}

//-----------------------------------------------------------------------------

/// Computes the given hash of the canonical GFA representation of the given graph.
pub fn hash<D: Digest, G: Graph>(graph: &G) -> String {
    let mut hasher = D::new();
    for bytes in graph.serialized_node_iter() {
        hasher.update(&bytes);
    }
    let hash = hasher.finalize();
    let mut result = String::with_capacity(2 * hash.len());
    for byte in hash.iter() {
        write!(result, "{:02x}", byte).unwrap();
    }
    result
}

/// Computes the stable name (pggname) of the given graph.
///
/// # Examples
///
/// ```
/// use pggname::Graph;
/// use gbz::GBZ;
/// use gbz::support;
/// use simple_sds::serialize;
///
/// let filename = support::get_test_data("example.gbz");
/// let graph: GBZ = serialize::load_from(&filename).unwrap();
/// let hash = pggname::stable_name(&graph);
/// assert_eq!(hash, "81b160c814182a12aaf95fd458e191590e95fb13c71e1c2f61ff827f605cf970");
/// ```
pub fn stable_name<G: Graph>(graph: &G) -> String {
    hash::<sha2::Sha256, G>(graph)
}

//-----------------------------------------------------------------------------

// Parses the orientation from GFA field.
fn parse_orientation(field: &[u8]) -> Result<Orientation, String> {
    match field {
        b"+" => Ok(Orientation::Forward),
        b"-" => Ok(Orientation::Reverse),
        _ => Err(format!("Invalid orientation: {}", String::from_utf8_lossy(field))),
    }
}

//-----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{GraphInt, GraphStr};
    use crate::test_utils;

    use gbz::GBZ;
    use gbz::support;
    use simple_sds::serialize;

    use std::fs::OpenOptions;
    use std::io::BufReader;

    struct TestCase {
        gfa_name: &'static str,
        gbz_name: &'static str,
        hash_gfa_int: &'static str,
        hash_gbz_int: &'static str,
        hash_gfa_str: &'static str,
    }

    const TEST_CASES: &[TestCase] = {
        &[
            TestCase {
                gfa_name: "example.gfa",
                gbz_name: "example.gbz",
                hash_gfa_int: "81b160c814182a12aaf95fd458e191590e95fb13c71e1c2f61ff827f605cf970",
                hash_gbz_int: "81b160c814182a12aaf95fd458e191590e95fb13c71e1c2f61ff827f605cf970",
                hash_gfa_str: "81b160c814182a12aaf95fd458e191590e95fb13c71e1c2f61ff827f605cf970",
            },
            TestCase {
                gfa_name: "translation.gfa",
                gbz_name: "translation.gbz",
                hash_gfa_int: "", // Non-numeric node ids.
                hash_gbz_int: "b834b724b50976560291fe7dc25d57679d513078158cdbf61dfa5a575cbd0497",
                hash_gfa_str: "2e6552e5e455f0d24f75c40f14ea66c0c67600861014853d55be842ced5f2ba4",
            }
        ]
    };

    #[test]
    fn test_gfa() {
        for test_case in TEST_CASES.iter() {
            let filename = support::get_test_data(&test_case.gfa_name);
            let file = OpenOptions::new()
                .read(true)
                .open(&filename)
                .unwrap();
            let reader = BufReader::new(file);
            let graph_int = parse_gfa::<GraphInt, _>(reader);
            if !test_case.hash_gfa_int.is_empty() {
                assert!(graph_int.is_ok(), "Failed to parse GraphInt {}", test_case.gfa_name);
                let (graph_int, _) = graph_int.unwrap();
                let hash_int = stable_name(&graph_int);
                assert_eq!(&hash_int, test_case.hash_gfa_int, "Wrong hash for GraphInt {}", test_case.gfa_name);
            } else {
                assert!(graph_int.is_err(), "GraphInt parsing should have failed for {}", test_case.gfa_name);
            }

            let file = OpenOptions::new()
                .read(true)
                .open(&filename)
                .unwrap();
            let reader = BufReader::new(file);
            let (graph_str, _) : (GraphStr, Option<GraphName>) = parse_gfa(reader).unwrap();
            let hash_str = stable_name(&graph_str);
            assert_eq!(&hash_str, test_case.hash_gfa_str, "Wrong hash for GraphStr {}", test_case.gfa_name);
        }
    }

    #[test]
    fn test_gbz() {
        for test_case in TEST_CASES.iter() {
            let filename = support::get_test_data(&test_case.gbz_name);
            let gbz: GBZ = serialize::load_from(&filename).unwrap();
            let hash_int = stable_name(&gbz);
            assert_eq!(&hash_int, test_case.hash_gbz_int, "Wrong hash for GBZ {}", test_case.gbz_name);
        }
    }

    #[test]
    fn stored_name_in_gfa() {
        for graph_name in ["base", "chopped", "subgraph"] {
            let no_name = test_utils::get_test_graph(graph_name, "noname", "gfa");
            let data = std::fs::read(&no_name).unwrap();
            let reader = BufReader::new(&data[..]);
            let (_, name) = parse_gfa::<GraphInt, _>(reader)
                .expect(&format!("Failed to read {}.noname.gfa", graph_name));
            assert!(name.is_none(), "Expected no name for {}.noname.gfa", graph_name);

            let with_name = test_utils::get_test_graph(graph_name, "name", "gfa");
            let data = std::fs::read(&with_name).unwrap();
            let reader = BufReader::new(&data[..]);
            let (graph, name) = parse_gfa::<GraphInt, _>(reader)
                .expect(&format!("Failed to read {}.name.gfa", graph_name));
            assert!(name.is_some(), "Expected a name for {}.name.gfa", graph_name);
            let expected = stable_name(&graph);
            let name = name.unwrap();
            assert_eq!(name.name(), Some(&expected), "Wrong name for {}.name.gfa", graph_name);
        }
    }
}

//-----------------------------------------------------------------------------
