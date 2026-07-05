use egui_graph_edit::{
    DataTypeTrait, Graph, GraphEditorState, InputParamKind, NodeDataTrait, NodeId, NodeResponse,
    NodeTemplateIter, NodeTemplateTrait, UserResponseTrait, WidgetValueTrait,
};

use crate::sound_change::{NucleusDeleteKind, Rule, RuleSelector, default_groups, default_skips};
use eframe::egui;
use eframe::epaint::text::TextWrapMode;
use egui::ecolor;
use egui_graph_edit::*;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::HashMap;
use crate::sound_change;

/// Additional (besides inputs and outputs) state to be stored inside each node.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct StepNodeData {
    rules: Vec<Rule>,
    value: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ParentChildGraph {
    children: HashMap<NodeId, Vec<NodeId>>,
    parents: HashMap<NodeId, NodeId>, // TODO: Creoles?
    influencing: HashMap<NodeId, Vec<NodeId>>,
    influencers: HashMap<NodeId, Vec<NodeId>>,
}

// Connection variant. Equal DataType means input port is compatible with output port.
// Typically an enum, but this example has only one connection type (any output can be connected to any input),
// so this type is dummied out.
#[derive(PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DummyDataType;

/// Type of the editable value that is used as a fallback for unconnected input node,
/// i.e. when some input to a node can be either constant or taken from another node,
/// this defines how to store that constant.
///
/// This example does not feature editable content within nodes, so this type is dummy.
#[derive(Copy, Clone, Debug, Default, Serialize, Deserialize)]
pub struct DummyValueType;

/// Typically an enum that lists node types.
/// In this example there is only one node type ("Node"),
/// so no this type is dummy.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct DummyNodeTemplate;

/// Additional events that bubble up from `NodeDataTrait::bottom_ui` back to your app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NResponse {
    AddRule(NodeId),
    AddChild(NodeId),
}

impl Into<NodeResponse<NResponse, StepNodeData>> for NResponse {
    fn into(self) -> NodeResponse<NResponse, StepNodeData> {
        NodeResponse::User(self)
    }
}

/// Supplementary, user-defined whole-graph state (i.e. a designated node)
/// Per-node supplemental infromation is stored elsewhere, not here.
///
/// This example does not use such state, so this type is dummied out.
#[derive(Serialize, Deserialize, Default)]
pub struct UserGraphState {
    debug: bool,
    dependencies: ParentChildGraph,
}

/// Defines how to render edges (connections) between nodes
impl DataTypeTrait<UserGraphState> for DummyDataType {
    fn data_type_color(&self, _user_state: &mut UserGraphState) -> ecolor::Color32 {
        egui::Color32::from_rgb(238, 207, 60)
    }

    fn name(&self) -> Cow<'_, str> {
        "edge".into()
    }
}

/// Defines how to name and construct each node variant and what inputs and
/// outputs each node variant has.
impl NodeTemplateTrait for DummyNodeTemplate {
    type NodeData = StepNodeData;
    type DataType = DummyDataType;
    type ValueType = DummyValueType;
    type UserState = UserGraphState;
    type CategoryType = &'static str;

    fn node_finder_label(&self, _user_state: &mut Self::UserState) -> Cow<'_, str> {
        "Node".into()
    }

    fn node_graph_label(&self, _user_state: &mut Self::UserState) -> String {
        "Node".to_owned()
    }

    fn user_data(&self, _user_state: &mut Self::UserState) -> Self::NodeData {
        StepNodeData::default()
    }

    fn build_node(
        &self,
        graph: &mut Graph<Self::NodeData, Self::DataType, Self::ValueType>,
        _user_state: &mut Self::UserState,
        node_id: NodeId,
    ) {
        graph.add_output_param(node_id, "c".to_owned(), DummyDataType);
        graph.add_output_param(node_id, "i".to_owned(), DummyDataType);
    }
}

/// Enumeration of all node variants to populate the context menu that allows creating nodes
pub struct AllMyNodeTemplates;
impl NodeTemplateIter for AllMyNodeTemplates {
    type Item = DummyNodeTemplate;

    fn all_kinds(&self) -> Vec<Self::Item> {
        vec![DummyNodeTemplate]
    }
}

/// Defines how to render input's GUI when it is not connected.
impl WidgetValueTrait for DummyValueType {
    type Response = NResponse;
    type UserState = UserGraphState;
    type NodeData = StepNodeData;
    fn value_widget(
        &mut self,
        _param_name: &str,
        _node_id: NodeId,
        ui: &mut egui::Ui,
        _user_state: &mut UserGraphState,
        _node_data: &StepNodeData,
    ) -> Vec<NResponse> {
        ui.label("x");
        Vec::new()
    }
}

impl UserResponseTrait for NResponse {}

/// Defines how to render node window (besides inputs and output ports)
impl NodeDataTrait for StepNodeData {
    type Response = NResponse;
    type UserState = UserGraphState;
    type DataType = DummyDataType;
    type ValueType = DummyValueType;

    fn bottom_ui(
        &self,
        ui: &mut egui::Ui,
        node_id: NodeId,
        _graph: &Graph<StepNodeData, DummyDataType, DummyValueType>,
        user_state: &mut Self::UserState,
    ) -> Vec<NodeResponse<NResponse, StepNodeData>>
    where
        NResponse: UserResponseTrait,
    {
        let mut responses = vec![];
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                for rule in &self.rules {
                    ui.code(rule.sub_rule.to_string());
                    if user_state.debug {
                        ui.label(format!("{:?}", rule.regex));
                    }
                }
                if ui.button("+").clicked() {
                    responses.push(NResponse::AddRule(node_id).into());
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                if ui
                    .add(egui::Button::new("add child").wrap_mode(TextWrapMode::Extend))
                    .clicked()
                {
                    responses.push(NodeResponse::User(NResponse::AddChild(node_id)));
                }
            });
        });
        if let Some(value) = self.value.as_ref() {
            ui.strong(value);
        }

        responses
    }
}

/// Main graph editor type
type MyEditorState = GraphEditorState<
    StepNodeData,
    DummyDataType,
    DummyValueType,
    DummyNodeTemplate,
    UserGraphState,
>;

#[derive(Debug)]
enum Popup {
    AddRule(NodeId, RuleSelector),
    Selector(sound_change::rules::RuleSelector),
}

#[derive(Default, Serialize, Deserialize)]
pub struct NodeGraphExampleSimple {
    state: MyEditorState,
    user_state: UserGraphState,
    #[serde(skip)]
    popup: Vec<Popup>,
    /// Text to display above the graph
    #[serde(skip)]
    cached_text_graph_description: String,
    #[serde(skip)]
    word_input: String,
}

fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "ipa_font".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/NotoSans.ttf" // Path to your TTF file
        ))),
    );

    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "ipa_font".to_owned());

    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("ipa_font".to_owned());

    ctx.set_fonts(fonts);
}

#[cfg(feature = "persistence")]
const PERSISTENCE_KEY: &str = "egui_graph_edit";

#[cfg(feature = "persistence")]
impl NodeGraphExampleSimple {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_custom_fonts(&cc.egui_ctx);
        let mut r: NodeGraphExampleSimple = cc.storage
            .and_then(|storage| eframe::get_value(storage, PERSISTENCE_KEY))
            .unwrap_or_default();
        r.popup.push(Popup::Selector(sound_change::rules::RuleSelector::default()));
        r
    }
}

impl eframe::App for NodeGraphExampleSimple {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Add a panel with buttons
        egui::Panel::top("top").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                egui::widgets::global_theme_preference_switch(ui);
                if ui.button("Create a node").clicked() {
                    // Add a node to the database inside egui-graph-edit.
                    let id = self.state.graph.add_node(
                        "Node".to_owned(),
                        StepNodeData::default(),
                        |_g, _id| {},
                    );
                    // Supplement z-order for the node (panic if missing)
                    self.state.node_order.push(id);
                    // Position the node within editor area (panic if missing)
                    self.state
                        .node_positions
                        .insert(id, egui::Pos2 { x: 20.0, y: 20.0 });
                    // Orientation of the node (panic if missing)
                    self.state
                        .node_orientations
                        .insert(id, NodeOrientation::LeftToRight);
                    // Fill in GUI within the node window, create inputs and outputs
                    DummyNodeTemplate.build_node(&mut self.state.graph, &mut self.user_state, id);
                    // Recalculate the line to display above the graph
                    self.cached_text_graph_description = self.calculate_result();
                }
            });
        });
        // Add a panel where textual representation of the graph will be displayed
        egui::Panel::top("result").show(ui, |ui| {
            ui.label(&self.cached_text_graph_description);
        });

        egui::Panel::top("word entry").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.word_input);
                if ui.button("Run").clicked() {
                    run_graph(
                        &mut self.state.graph,
                        &self.user_state.dependencies,
                        &self.word_input,
                    );
                }
            });
            ui.add(egui_widget_ext::toggle_switch(&mut self.user_state.debug));
        });

        // Add main panel with the interactive graph
        egui::CentralPanel::default().show(ui, |ui| {
        });

    }

    #[cfg(feature = "persistence")]
    /// If the persistence function is enabled,
    /// Called by the frame work to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, PERSISTENCE_KEY, &self);
    }
}

impl NodeGraphExampleSimple {
    fn old_popups(&mut self, ui: &mut egui::Ui) {
        self.popup.retain_mut(|p| {
            let mut window_open = true;
            let mut open = true;
            match p {
                Popup::AddRule(node_id, value) => {
                    egui::Window::new("Add rule")
                        .open(&mut window_open)
                        .show(ui.ctx(), |ui| {
                            egui::ComboBox::from_label("Select Rule")
                                .selected_text(format!("{:?}", value))
                                .show_ui(ui, |ui| {
                                    let sc = RuleSelector::SimpleChange {
                                        mapping: vec![],
                                        before: String::new(),
                                        after: String::new(),
                                    };
                                    let sc_name = sc.name();
                                    ui.selectable_value(value, sc, sc_name);
                                    ui.selectable_value(
                                        value,
                                        RuleSelector::NucleusDelete {
                                            kind: NucleusDeleteKind::BeforeStress,
                                        },
                                        "DeleteBeforeStress",
                                    );
                                });
                            value.show(ui);
                            if ui.button("Save").clicked() {
                                if *value == RuleSelector::None {
                                    // Don't allow "None" Rules for now
                                } else {
                                    open = false;
                                    self.state
                                        .graph
                                        .nodes
                                        .get_mut(*node_id)
                                        .unwrap()
                                        .user_data
                                        .rules
                                        .push(Rule::from_sub_rule(value.build()));
                                }
                            }
                        });
                }
                Popup::Selector(sel) => {
                    egui::Window::new("Select rule").show(ui.ctx(), |ui| {
                        sel.show(ui);
                    });
                }
            }
            open && window_open
        });
    }

    fn old_graph(&mut self, ui: &mut egui::Ui) {
        // Triger graph display and obtain user interaction events, if any.
        let ret = self.state.draw_graph_editor(
            ui,
            AllMyNodeTemplates,
            &mut self.user_state,
            Vec::default(),
        );

        ui.separator();

        ui.add(egui::github_link_file!(
                "https://github.com/emilk/eframe_template/blob/main/",
                "Source code."
            ));

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            powered_by_egui_and_eframe(ui);
            egui::warn_if_debug_build(ui);
        });
        // On any significant user interaction (i.e. creating or removing a node,
        // adding or removing an edge) recalculate the line.
        //
        // Insignificant interactions (like dragging things around)
        // are not included in `node_responses`
        if !ret.node_responses.is_empty() {
            self.cached_text_graph_description = self.calculate_result();
        }

        for r in ret.node_responses {
            match r {
                NodeResponse::User(NResponse::AddRule(id)) => {
                    self.popup.push(Popup::AddRule(id, RuleSelector::None));
                }
                NodeResponse::User(NResponse::AddChild(parent_id)) => {
                    let child_name = "Child".to_owned();
                    let id = self.state.graph.add_node(
                        child_name,
                        StepNodeData::default(),
                        |_g, _id| {},
                    );
                    // Supplement z-order for the node (panic if missing)
                    self.state.node_order.push(id);
                    // Position the node within editor area (panic if missing)
                    let position = self.state.node_positions.get(parent_id).unwrap();
                    let children_count = self
                        .user_state
                        .dependencies
                        .children
                        .get(&parent_id)
                        .map(|v| v.len())
                        .unwrap_or_default();
                    self.state.node_positions.insert(
                        id,
                        egui::Pos2 {
                            x: position.x + 300.,
                            y: position.y + (150. * children_count as f32),
                        },
                    );
                    self.user_state
                        .dependencies
                        .children
                        .entry(parent_id)
                        .or_default()
                        .push(id);
                    self.user_state.dependencies.parents.insert(id, parent_id);
                    // Orientation of the node (panic if missing)
                    self.state
                        .node_orientations
                        .insert(id, NodeOrientation::LeftToRight);
                    // Fill in GUI within the node window, create inputs and outputs
                    DummyNodeTemplate.build_node(
                        &mut self.state.graph,
                        &mut self.user_state,
                        id,
                    );
                    let out_id = self.state.graph.nodes.get(parent_id).unwrap().outputs[0].1;
                    let in_id = self.state.graph.add_input_param(
                        id,
                        "p".to_owned(),
                        DummyDataType,
                        DummyValueType,
                        InputParamKind::ConnectionOnly,
                        true,
                    );
                    self.state.graph.add_connection(out_id, in_id);
                    // Recalculate the line to display above the graph
                    self.cached_text_graph_description = self.calculate_result();
                }
                NodeResponse::DeleteNodeUi(id) => {
                    let parent = self.user_state.dependencies.parents.get(&id).copied();
                    if let Some(children) = parent
                        .and_then(|pid| self.user_state.dependencies.children.get_mut(&pid))
                    {
                        children.retain(|v| *v != id);
                    }
                    if let Some(children) =
                        self.user_state.dependencies.children.get(&id).cloned()
                    {
                        for c in children {
                            self.user_state.dependencies.parents.remove(&c);
                        }
                    }
                    self.user_state.dependencies.children.remove(&id);
                    self.user_state.dependencies.parents.remove(&id);
                }
                _ => {}
            }
        }
    }
}

fn run_graph(
    graph: &mut Graph<StepNodeData, DummyDataType, DummyValueType>,
    dependencies: &ParentChildGraph,
    input: &String,
) {
    for (_, n) in graph.nodes.iter_mut() {
        n.user_data.value = None;
    }
    let roots = graph
        .nodes
        .iter()
        .filter(|(_, n)| n.inputs.is_empty())
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    for id in roots {
        run_node(graph, dependencies, input.clone(), id);
    }
}

fn run_node(
    graph: &mut Graph<StepNodeData, DummyDataType, DummyValueType>,
    dependencies: &ParentChildGraph,
    input: String,
    node_id: NodeId,
) {
    let mut output = input;
    for r in graph
        .nodes
        .get_mut(node_id)
        .unwrap()
        .user_data
        .rules
        .iter_mut()
    {
        output = r.apply(output, &default_groups(), default_skips()); // TODO: Don't always create groups
    }
    if let Some(children) = dependencies.children.get(&node_id) {
        for c in children {
            run_node(graph, dependencies, output.clone(), *c);
        }
    }
    graph.nodes.get_mut(node_id).unwrap().user_data.value = Some(output);
}

impl NodeGraphExampleSimple {
    /// Walk the graph and calculate an S-expression that is shaped like the graph
    fn calculate_result(&self) -> String {
        // BTreeMap instead of HashMap to avoid chaotic reorderings within the resulting text
        use std::collections::BTreeMap;
        // Information about node position within hierarchy.
        struct NodeInfo {
            ins: Vec<NodeId>,
            leaf: bool,
            /// Replace this node with "..." when printing,
            /// as it was already printed before; prevent endless recursion.
            printed: std::cell::Cell<bool>,
        }
        // Initial filling of the node table
        let mut nodes: BTreeMap<NodeId, NodeInfo> = self
            .state
            .graph
            .iter_nodes()
            .map(|x| {
                (
                    x,
                    NodeInfo {
                        ins: vec![],
                        leaf: true,
                        printed: false.into(),
                    },
                )
            })
            .collect();
        // Adding inner (i.e. parent) node pointers
        for (input_id, output_id) in self.state.graph.iter_connections() {
            // lookup information about connection details
            // (in our case, from where to where it is going)
            let input = self.state.graph.inputs.get(input_id).unwrap();
            let output = self.state.graph.outputs.get(output_id).unwrap();
            nodes.get_mut(&input.node).unwrap().ins.push(output.node);
            nodes.get_mut(&output.node).unwrap().leaf = false;
        }

        // Output buffer
        let mut out = String::with_capacity(128);

        // Recursive function to output the S-expression
        fn printer(out: &mut String, nid: NodeId, db: &BTreeMap<NodeId, NodeInfo>) {
            let info = db.get(&nid).unwrap();
            if info.printed.get() {
                out.push_str("...");
                return;
            }
            info.printed.set(true);
            out.push_str("(node ");
            for input in &info.ins {
                printer(out, *input, db);
            }
            out.push_str(") ");
            info.printed.set(true);
        }

        // Iterate leaf nodes and print them
        for (id, info) in nodes.iter() {
            if !info.leaf {
                continue;
            }
            printer(&mut out, *id, &nodes);
        }

        out
    }
}

fn powered_by_egui_and_eframe(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label("Powered by ");
        ui.hyperlink_to("egui", "https://github.com/emilk/egui");
        ui.label(" and ");
        ui.hyperlink_to(
            "eframe",
            "https://github.com/emilk/egui/tree/master/crates/eframe",
        );
        ui.label(".");
    });
}

// egui::Panel::top("top_panel").show_inside(ui, |ui| {
// // The top panel is often a good place for a menu bar:
//
// egui::MenuBar::new().ui(ui, |ui| {
// // NOTE: no File->Quit on web pages!
// let is_web = cfg!(target_arch = "wasm32");
// if !is_web {
// ui.menu_button("File", |ui| {
// if ui.button("Quit").clicked() {
// ui.send_viewport_cmd(egui::ViewportCommand::Close);
// }
// });
// ui.add_space(16.0);
// }
//
// egui::widgets::global_theme_preference_buttons(ui);
// });
// });
