use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{self as gtk};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use relm4::factory::{DynamicIndex, FactoryComponent, FactorySender, FactoryVecDeque};
use relm4::prelude::*;

use crate::config::{config_dir, BindEntry, Category, Config};

const DEFAULT_CSS: &str = include_str!("../../style.css");

fn build_bind_list_view(store: &gio::ListStore) -> gtk::ListView {
    let selection = gtk::NoSelection::new(Some(store.clone()));
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(|_, obj| {
        let Some(list_item) = obj.downcast_ref::<gtk::ListItem>() else {
            return;
        };

        let row = gtk::Box::builder()
            .css_classes(["bind-row"])
            .orientation(gtk::Orientation::Horizontal)
            .spacing(16)
            .hexpand(true)
            .build();

        let subcat_label = gtk::Label::builder()
            .css_classes(["bind-subcat"])
            .xalign(0.0)
            .valign(gtk::Align::Center)
            .width_request(115)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();

        let desc_label = gtk::Label::builder()
            .css_classes(["bind-desc"])
            .xalign(0.0)
            .valign(gtk::Align::Center)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();

        let key_label = gtk::Label::builder()
            .css_classes(["kbd-badge"])
            .valign(gtk::Align::Center)
            .build();

        row.append(&subcat_label);
        row.append(&desc_label);
        row.append(&key_label);
        list_item.set_child(Some(&row));
    });

    factory.connect_bind(|_, obj| {
        let Some(list_item) = obj.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(item) = list_item.item().and_downcast::<glib::BoxedAnyObject>() else {
            return;
        };
        let entry = item.borrow::<BindEntry>();
        let Some(row) = list_item.child().and_downcast::<gtk::Box>() else {
            return;
        };
        let Some(subcat_label) = row.first_child().and_downcast::<gtk::Label>() else {
            return;
        };
        let Some(desc_label) = subcat_label.next_sibling().and_downcast::<gtk::Label>() else {
            return;
        };
        let Some(key_label) = desc_label.next_sibling().and_downcast::<gtk::Label>() else {
            return;
        };

        let subcat_text = if entry.subcat.is_empty() {
            entry.cat.as_str()
        } else {
            entry.subcat.as_str()
        };
        subcat_label.set_label(subcat_text);
        desc_label.set_label(&entry.desc);
        key_label.set_label(&entry.key);
    });

    let list_view = gtk::ListView::new(Some(selection), Some(factory));
    list_view.add_css_class("bind-list");
    list_view
}

struct CategoryButton {
    category: Category,
    active: bool,
}

#[derive(Debug)]
enum CategoryButtonMsg {
    SetActive(bool),
}

#[relm4::factory]
impl FactoryComponent for CategoryButton {
    type Init = (Category, bool);
    type Input = CategoryButtonMsg;
    type Output = String;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Button {
            #[watch]
            set_css_classes: if self.active { &["cat-btn", "active"] } else { &["cat-btn"] },
            connect_clicked[sender, id = self.category.id.clone()] => move |_| {
                let _ = sender.output(id.clone());
            },

            gtk::Box {
                set_spacing: 10,

                gtk::Label {
                    add_css_class: "cat-icon",
                    set_label: &self.category.icon,
                    set_visible: !self.category.icon.is_empty(),
                    set_xalign: 0.5,
                    set_valign: gtk::Align::Center,
                    set_width_request: 22,
                },

                gtk::Label {
                    set_label: &self.category.name,
                    set_xalign: 0.0,
                    set_valign: gtk::Align::Center,
                    set_hexpand: true,
                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                },
            },
        }
    }

    fn init_model(
        (category, active): Self::Init,
        _index: &DynamicIndex,
        _sender: FactorySender<Self>,
    ) -> Self {
        Self { category, active }
    }

    fn update(&mut self, msg: Self::Input, _sender: FactorySender<Self>) {
        match msg {
            CategoryButtonMsg::SetActive(active) => self.active = active,
        }
    }
}

pub struct AppModel {
    config: Config,
    current_category_id: String,
    search_query: String,
    category_buttons: FactoryVecDeque<CategoryButton>,
    bind_store: gio::ListStore,
    visible_count: usize,
    search_entry: gtk::Entry,
}

#[derive(Debug)]
pub enum AppMsg {
    SelectCategory(String),
    SearchChanged(String),
    ClearSearch,
    Dismiss,
}

impl AppModel {
    fn current_category_name(&self) -> &str {
        self.config
            .categories
            .iter()
            .find(|c| c.id == self.current_category_id)
            .map(|c| c.name.as_str())
            .unwrap_or("Keybindings")
    }

    fn rebuild_rows(&mut self) {
        let query_lower = self.search_query.trim().to_lowercase();
        let items: Vec<glib::BoxedAnyObject> = self
            .config
            .binds
            .iter()
            .filter(|entry| entry.matches(&self.current_category_id, &query_lower))
            .cloned()
            .map(glib::BoxedAnyObject::new)
            .collect();
        self.visible_count = items.len();
        self.bind_store.splice(0, self.bind_store.n_items(), &items);
    }

    fn sync_category_buttons(&mut self) {
        for (idx, cat) in self.config.categories.iter().enumerate() {
            self.category_buttons.send(
                idx,
                CategoryButtonMsg::SetActive(cat.id == self.current_category_id),
            );
        }
    }
}

#[relm4::component(pub)]
impl SimpleComponent for AppModel {
    type Init = Config;
    type Input = AppMsg;
    type Output = ();

    view! {
        #[name = "window"]
        gtk::Window {
            add_css_class: "keybinds-overlay",
            set_decorated: false,

            #[name = "backdrop"]
            gtk::Box {
                add_css_class: "backdrop",
                set_orientation: gtk::Orientation::Vertical,
                set_halign: gtk::Align::Fill,
                set_valign: gtk::Align::Fill,
                set_hexpand: true,
                set_vexpand: true,

                #[name = "card"]
                gtk::Box {
                    add_css_class: "modal-card",
                    set_orientation: gtk::Orientation::Vertical,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_vexpand: true,
                    set_size_request: (1220, 780),
                    set_overflow: gtk::Overflow::Hidden,

                    // Header Bar
                    gtk::Box {
                        add_css_class: "modal-header",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 12,
                        set_hexpand: true,

                        gtk::Label {
                            add_css_class: "header-icon",
                            set_label: "󰌌",
                        },

                        gtk::Label {
                            add_css_class: "header-title",
                            set_label: "Keybindings Cheatsheet",
                        },

                        gtk::Box {
                            set_hexpand: true,
                        },

                        // Search pill
                        gtk::Box {
                            add_css_class: "search-box",
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 8,
                            set_valign: gtk::Align::Center,
                            set_hexpand: false,
                            set_width_request: 280,

                            gtk::Label {
                                add_css_class: "search-icon",
                                set_label: "",
                            },

                            #[local_ref]
                            search_entry -> gtk::Entry {
                                add_css_class: "search-entry",
                                set_hexpand: true,
                                set_has_frame: false,
                                set_placeholder_text: Some("Search binds, actions…"),
                                connect_changed[sender] => move |entry| {
                                    sender.input(AppMsg::SearchChanged(entry.text().to_string()));
                                },
                            },

                            gtk::Button {
                                add_css_class: "clear-btn",
                                set_label: "󰅖",
                                #[watch]
                                set_visible: !model.search_query.is_empty(),
                                connect_clicked => AppMsg::ClearSearch,
                            },
                        },

                        gtk::Button {
                            add_css_class: "close-btn",
                            set_label: "✕",
                            set_valign: gtk::Align::Center,
                            connect_clicked => AppMsg::Dismiss,
                        },
                    },

                    // Body: Sidebar + Keybindings List
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_hexpand: true,
                        set_vexpand: true,

                        // Left Sidebar
                        gtk::Box {
                            add_css_class: "sidebar",
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 4,
                            set_hexpand: false,
                            set_vexpand: true,
                            set_width_request: 210,

                            #[local_ref]
                            category_box -> gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_spacing: 4,
                            },

                            gtk::Box {
                                set_vexpand: true,
                            },

                            gtk::Label {
                                add_css_class: "sidebar-hint",
                                set_label: "Esc or click outside to close",
                                set_halign: gtk::Align::Center,
                                set_wrap: true,
                                set_justify: gtk::Justification::Center,
                            },
                        },

                        // Right Main Content
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            set_vexpand: true,

                            // Sub-header with category title and count pill
                            gtk::Box {
                                add_css_class: "content-subheader",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 12,
                                set_hexpand: true,

                                gtk::Label {
                                    add_css_class: "content-title",
                                    #[watch]
                                    set_label: model.current_category_name(),
                                },

                                gtk::Label {
                                    add_css_class: "count-badge",
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    set_label: &format!("{} bindings", model.visible_count),
                                },
                            },

                            // Scrollable keybindings list
                            gtk::ScrolledWindow {
                                set_hexpand: true,
                                set_vexpand: true,
                                set_hscrollbar_policy: gtk::PolicyType::Never,

                                #[local_ref]
                                bind_list -> gtk::ListView {},
                            },
                        },
                    },
                },
            },
        }
    }

    fn init(
        config: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        if let Some(settings) = gtk::Settings::default() {
            settings.set_gtk_hint_font_metrics(true);
        }
        load_css();

        // Configure gtk4-layer-shell
        root.init_layer_shell();
        root.set_layer(Layer::Overlay);
        root.set_keyboard_mode(KeyboardMode::Exclusive);
        root.set_namespace(Some("rs-keybinds"));
        root.set_exclusive_zone(-1);
        root.set_anchor(Edge::Top, true);
        root.set_anchor(Edge::Bottom, true);
        root.set_anchor(Edge::Left, true);
        root.set_anchor(Edge::Right, true);

        let initial_category = config
            .categories
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_else(|| "All".to_string());

        let mut category_buttons = FactoryVecDeque::builder()
            .launch(gtk::Box::default())
            .forward(sender.input_sender(), AppMsg::SelectCategory);

        {
            let mut guard = category_buttons.guard();
            for cat in &config.categories {
                let is_active = cat.id == initial_category;
                guard.push_back((cat.clone(), is_active));
            }
        }

        let bind_store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let bind_list = build_bind_list_view(&bind_store);

        let search_entry = gtk::Entry::new();

        let mut model = AppModel {
            config,
            current_category_id: initial_category,
            search_query: String::new(),
            category_buttons,
            bind_store,
            visible_count: 0,
            search_entry: search_entry.clone(),
        };
        model.rebuild_rows();

        let category_box = model.category_buttons.widget();
        let widgets = view_output!();

        // Dismiss on Escape key
        let key_ctrl = gtk::EventControllerKey::new();
        let dismiss_sender = sender.clone();
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                dismiss_sender.input(AppMsg::Dismiss);
                gtk::glib::Propagation::Stop
            } else {
                gtk::glib::Propagation::Proceed
            }
        });
        root.add_controller(key_ctrl);

        // Dismiss on background click outside the modal card
        let bg_click = gtk::GestureClick::new();
        let bg_sender = sender.clone();
        let card = widgets.card.clone();
        let backdrop = widgets.backdrop.clone();
        bg_click.connect_released(move |_, _, x, y| {
            if let Some(bounds) = card.compute_bounds(&backdrop) {
                let point = gtk4::graphene::Point::new(x as f32, y as f32);
                if !bounds.contains_point(&point) {
                    bg_sender.input(AppMsg::Dismiss);
                }
            }
        });
        widgets.backdrop.add_controller(bg_click);

        // Focus search entry on startup
        search_entry.grab_focus();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>) {
        match msg {
            AppMsg::SelectCategory(cat_id) => {
                self.current_category_id = cat_id;
                self.sync_category_buttons();
                self.rebuild_rows();
            }
            AppMsg::SearchChanged(query) => {
                self.search_query = query;
                self.rebuild_rows();
            }
            AppMsg::ClearSearch => {
                self.search_query.clear();
                self.search_entry.set_text("");
                self.search_entry.grab_focus();
                self.rebuild_rows();
            }
            AppMsg::Dismiss => {
                relm4::main_application().quit();
            }
        }
    }
}

fn load_css() {
    let Some(display) = gdk::Display::default() else {
        return;
    };

    let base_provider = gtk::CssProvider::new();
    base_provider.load_from_data(DEFAULT_CSS);
    gtk::style_context_add_provider_for_display(
        &display,
        &base_provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    if let Some(app_dir) = config_dir() {
        for (filename, priority) in [
            ("colors.css", gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1),
            ("style.css", gtk::STYLE_PROVIDER_PRIORITY_USER),
        ] {
            let path = app_dir.join(filename);
            if path.is_file() {
                let provider = gtk::CssProvider::new();
                provider.load_from_path(&path);
                gtk::style_context_add_provider_for_display(&display, &provider, priority);
            }
        }
    }
}
