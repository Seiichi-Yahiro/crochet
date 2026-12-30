use crate::pattern::{
    Decrease, Group, Increase, Instruction, MagicRing, Pattern, PatternStartInstruction,
    STITCH_LENGTH, Stitch, StitchKind,
};
use bevy::log::*;
use bevy::math::Vec3;
use bevy::prelude::Resource;
use std::collections::HashMap;
use std::f32::consts::TAU;

type NodeId = usize;
type EdgeId = usize;

#[derive(Debug, Clone)]
pub struct NodeData {
    id: NodeId,
    pos: Vec3,
    velocity: Vec3,
    edges: Vec<EdgeId>,
    stitch: StitchKind,
}

impl NodeData {
    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn pos(&self) -> Vec3 {
        self.pos
    }
}

#[derive(Debug, Clone)]
pub struct EdgeData {
    id: EdgeId,
    from: NodeId,
    to: NodeId,
    length: f32,
    is_main: bool,
}

impl EdgeData {
    pub fn id(&self) -> EdgeId {
        self.id
    }

    pub fn from(&self) -> NodeId {
        self.from
    }

    pub fn to(&self) -> NodeId {
        self.to
    }

    pub fn length(&self) -> f32 {
        self.length
    }

    pub fn is_main(&self) -> bool {
        self.is_main
    }
}

#[derive(Debug, Clone)]
pub struct EdgeWithNodes<'a> {
    pub edge: &'a EdgeData,
    pub from: &'a NodeData,
    pub to: &'a NodeData,
}

#[derive(Debug, Clone)]
pub struct GraphStitch {
    node_id: NodeId,
    insertions: Vec<NodeId>,
}

impl GraphStitch {
    fn new(node_id: NodeId) -> Self {
        Self {
            node_id,
            insertions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Resource)]
pub struct CrochetGraph {
    nodes: Vec<NodeData>,
    edges: Vec<EdgeData>,

    edge_map: HashMap<(NodeId, NodeId), EdgeId>,

    stitches: Vec<GraphStitch>,
}

impl From<&Pattern> for CrochetGraph {
    fn from(pattern: &Pattern) -> Self {
        let mut graph = Self::new();

        #[derive(PartialEq, Eq)]
        enum Mode {
            Flat,
            Circular,
        }
        // TODO turn chains cannot be inserted

        let mut prev_row_node_ids = Vec::<NodeId>::new();
        let mut mode = Mode::Flat;

        match pattern.initial() {
            PatternStartInstruction::MagicRing(MagicRing { stitches }) => {
                mode = Mode::Circular;
                prev_row_node_ids = graph.magic_ring(stitches);
            }
            PatternStartInstruction::Chain(_) => {
                mode = Mode::Flat;
                todo!()
            }
        }

        for row in pattern.rows() {
            let consumable_nodes: &mut dyn Iterator<Item = NodeId> = match mode {
                Mode::Circular => &mut prev_row_node_ids.iter().copied(),
                Mode::Flat => &mut prev_row_node_ids.iter().rev().copied(),
            };

            let mut next_node_ids = Vec::new();

            for instruction in row.instructions() {
                match *instruction {
                    Instruction::Stitch(Stitch { executions, kind }) => match kind {
                        StitchKind::Skip => {
                            todo!()
                        }
                        StitchKind::Chain => {
                            for _ in 0..executions {
                                let node_id = graph.create_stitch(kind, &[]);
                                next_node_ids.push(node_id);
                            }
                        }
                        _ => {
                            for _ in 0..executions {
                                let consumed_node_id = consumable_nodes.next().unwrap();
                                let node_id = graph.create_stitch(kind, &[consumed_node_id]);
                                next_node_ids.push(node_id);
                            }
                        }
                    },
                    Instruction::Increase(Increase {
                        executions,
                        ref stitches,
                    }) => {
                        debug_assert!(stitches.len() >= 2);

                        for _ in 0..executions {
                            let consumed_node_id = consumable_nodes.next().unwrap();

                            for kind in stitches.iter().flatten() {
                                let node_id = graph.create_stitch(kind, &[consumed_node_id]);
                                next_node_ids.push(node_id);
                            }
                        }
                    }
                    Instruction::Decrease(Decrease {
                        executions,
                        kind,
                        stitch_together_amount,
                    }) => {
                        let together_amount = stitch_together_amount as usize;
                        debug_assert!(together_amount >= 2);

                        for _ in 0..executions {
                            let consumed_nodes: Vec<_> =
                                consumable_nodes.take(together_amount).collect();

                            if consumed_nodes.len() < together_amount {
                                panic!(
                                    "Tried to decrease over {} stitches but only {} were available",
                                    together_amount,
                                    consumed_nodes.len()
                                );
                            }

                            let node_id = graph.create_stitch(kind, &consumed_nodes);
                            next_node_ids.push(node_id);
                        }
                    }
                    Instruction::Group(Group {
                        executions,
                        ref instructions,
                    }) => {
                        todo!()
                    }
                }
            }

            prev_row_node_ids = next_node_ids;
        }

        graph
    }
}

impl CrochetGraph {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            edge_map: HashMap::new(),
            stitches: Vec::new(),
        }
    }

    fn add_node(&mut self, pos: Vec3, stitch: StitchKind) -> NodeId {
        let id = self.nodes.len();

        self.nodes.push(NodeData {
            id,
            pos,
            velocity: Vec3::ZERO,
            edges: Vec::new(),
            stitch,
        });

        id
    }

    fn add_edge(&mut self, from: NodeId, to: NodeId, length: f32, is_main: bool) -> EdgeId {
        let id = self.edges.len();

        self.edges.push(EdgeData {
            id,
            from,
            to,
            length,
            is_main,
        });

        self.nodes[from].edges.push(id);
        self.nodes[to].edges.push(id);

        let key = (from, to);

        if self.edge_map.contains_key(&key) {
            panic!("Edge {}-{} already exists", from, to);
        }

        self.edge_map.insert(key, id);

        id
    }

    pub fn nodes(&self) -> &[NodeData] {
        &self.nodes
    }

    pub fn edges(&self) -> &[EdgeData] {
        &self.edges
    }

    pub fn edges_with_nodes(&self) -> impl Iterator<Item = EdgeWithNodes<'_>> {
        self.edges.iter().map(|edge| EdgeWithNodes {
            edge,
            from: &self.nodes[edge.from],
            to: &self.nodes[edge.to],
        })
    }

    pub fn stitches(&self) -> &[GraphStitch] {
        &self.stitches
    }

    pub fn update(&mut self, delta_time: f32) {
        let mut forces = vec![Vec3::ZERO; self.nodes.len()];

        let repulsion_strength = 0.001;

        for node_a in self.nodes.iter() {
            for node_b in self.nodes.iter() {
                let difference = node_a.pos - node_b.pos;
                let distance = difference.length();

                if distance < f32::EPSILON || distance > STITCH_LENGTH * 2.0 {
                    continue;
                }

                let direction = difference / distance;
                let repellent_force =
                    direction * (repulsion_strength * repulsion_strength) / distance;

                forces[node_a.id] += repellent_force;
            }
        }

        let spring_stiffness = 1.5;

        for (edge, node_a, node_b) in self
            .edges()
            .iter()
            .map(|edge| (edge, &self.nodes[edge.from], &self.nodes[edge.to]))
        {
            let difference = node_a.pos - node_b.pos;
            let distance = difference.length();

            if distance < f32::EPSILON {
                continue;
            }

            let direction = difference / distance;
            let displacement = distance - edge.length;
            let attracting_force = direction * displacement * spring_stiffness;

            forces[node_a.id] -= attracting_force;
            forces[node_b.id] += attracting_force;
        }

        //let gravity = Vec3::new(0.0, -0.0001, 0.0);
        let damping = 0.99;

        forces.iter_mut().for_each(|force| {
            //*force += gravity;
            *force = force.clamp_length_max(0.01);
        });

        for (i, node) in self.nodes.iter_mut().enumerate() {
            let force = forces[i];

            node.velocity += force * delta_time;
            node.velocity *= (-damping * delta_time).exp();
            node.pos += node.velocity * delta_time;
            //node.pos.y = node.pos.y.max(0.0);
        }
    }
}

impl CrochetGraph {
    fn magic_ring(&mut self, stitches: &[Stitch]) -> Vec<NodeId> {
        // TODO verify first command
        // TODO only stitches with insertions

        let stitch_count: u32 = stitches.iter().map(|st| st.executions).sum();

        let radius = stitch_count as f32 * STITCH_LENGTH / TAU;
        let angle_step = TAU / stitch_count as f32;

        let position = |index: u32| {
            let angle = angle_step * index as f32;
            Vec3::new(-radius * angle.sin(), 0.0, radius * angle.cos())
        };

        let center_node = self.add_node(Vec3::ZERO, StitchKind::Chain); // TODO

        let mut stitch_nodes = Vec::with_capacity(stitch_count as usize);

        for (index, stitch) in stitches.iter().flatten().enumerate() {
            let node_id = self.add_node(position(index as u32), stitch);

            if let Some(&previous_node_id) = stitch_nodes.last() {
                self.add_edge(previous_node_id, node_id, STITCH_LENGTH, true);
            }

            self.add_edge(center_node, node_id, STITCH_LENGTH, false);

            stitch_nodes.push(node_id);

            let mut graph_stitch = GraphStitch::new(node_id);
            graph_stitch.insertions.push(center_node);
            self.stitches.push(graph_stitch);
        }

        let first_node_id = stitch_nodes[0];
        let last_node_id = *stitch_nodes.last().unwrap();

        self.add_edge(last_node_id, first_node_id, STITCH_LENGTH, false);

        stitch_nodes
    }

    fn calculate_stitch_position(
        &self,
        stitch_length: f32,
        stitch_height: f32,
        last_node_id: NodeId,
        insertions: &[NodeId],
    ) -> Vec3 {
        let last_node_pos = self.nodes[last_node_id].pos;

        let direction = if insertions.is_empty() {
            if self.stitches.len() == 1 {
                Vec3::new(stitch_length * 0.1, stitch_height, 0.0).normalize()
            } else {
                let second_last_node_id = self.stitches[self.stitches.len() - 2].node_id;
                let second_last_node_pos = self.nodes[second_last_node_id].pos;
                (last_node_pos - second_last_node_pos).normalize_or_zero()
            }
        } else {
            let average_insertion_pos = insertions
                .iter()
                .map(|node_id| self.nodes[*node_id].pos)
                .sum::<Vec3>()
                / insertions.len() as f32;

            (average_insertion_pos - last_node_pos).normalize_or_zero()
        };

        last_node_pos + direction * stitch_length + Vec3::new(0.0, stitch_height, 0.0)
    }

    fn create_stitch(&mut self, stitch: StitchKind, insertions: &[NodeId]) -> NodeId {
        let stitch_height = stitch.height();

        if let Some(last_stitch) = self.stitches.last() {
            let last_node_id = last_stitch.node_id;

            let pos = self.calculate_stitch_position(
                STITCH_LENGTH,
                stitch_height,
                last_node_id,
                insertions,
            );

            let node_id = self.add_node(pos, stitch);

            self.add_edge(last_node_id, node_id, STITCH_LENGTH, true);

            for &insertion in insertions {
                self.add_edge(insertion, node_id, stitch_height, false);
            }

            let mut graph_stitch = GraphStitch::new(node_id);
            graph_stitch.insertions = insertions.to_vec();
            self.stitches.push(graph_stitch);

            node_id
        } else {
            if !insertions.is_empty() {
                error!("Can't insert stitch because there are no stitches yet");
            }

            let pos = Vec3::ZERO;
            let node_id = self.add_node(pos, stitch);

            let graph_stitch = GraphStitch::new(node_id);
            self.stitches.push(graph_stitch);

            node_id
        }
    }
}
