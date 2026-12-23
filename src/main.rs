mod db;
mod engine;
mod models;
mod seed_data;
mod views;

use dioxus::prelude::*;

use crate::db::{initialize_dataset, MongoService};
use crate::models::ScoringWeights;
use crate::seed_data::{seed_alumni, seed_prodis, seed_ptns, seed_schools};
use crate::views::{
    admin::AdminView, alumni::AlumniView, bandingkan::BandingkanView, home::HomeView,
    ptn::PtnDirectoryView, rasionalisasi::RasionalisasiView, ActiveTab,
};

const MAIN_CSS: &str = include_str!("../assets/main.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut active_tab = use_signal(|| ActiveTab::Home);
    let mut schools = use_signal(seed_schools);
    let mut ptns = use_signal(seed_ptns);
    let mut prodis = use_signal(seed_prodis);
    let mut alumni = use_signal(seed_alumni);
    let mut mongo = use_signal(|| Option::<MongoService>::None);
    let weights = use_signal(ScoringWeights::default);
    let selected_prodi_for_rasio = use_signal(String::new);

    // Async connect to MongoDB Atlas on startup (non-blocking UI)
    use_effect(move || {
        spawn(async move {
            let loaded = initialize_dataset().await;
            schools.set(loaded.schools);
            ptns.set(loaded.ptns);
            prodis.set(loaded.prodis);
            alumni.set(loaded.alumni);
            mongo.set(loaded.mongo);
        });
    });

    let current_tab = active_tab.read().clone();
    let is_mongo = mongo.read().is_some();

    let nav_items = [
        (ActiveTab::Home, "Beranda"),
        (ActiveTab::Rasionalisasi, "Rasionalisasi"),
        (ActiveTab::Ptn, "Data PTN"),
        (ActiveTab::Bandingkan, "Bandingkan"),
        (ActiveTab::Alumni, "Alumni"),
        (ActiveTab::Admin, "Admin"),
    ];

    rsx! {
        style { "{MAIN_CSS}" }
        div { class: "app-shell",
            // Laptop / Desktop Topbar
            header { class: "topbar",
                div {
                    class: "brand",
                    onclick: move |_| active_tab.set(ActiveTab::Home),
                    div { class: "brand-icon", "RS" }
                    div {
                        div { class: "brand-title", "RasioSNBP" }
                        div { class: "brand-sub", "Rust Desktop & Tablet · 2027" }
                    }
                }

                nav { class: "nav-desktop",
                    for (tab, label) in nav_items.iter() {
                        {
                            let t = tab.clone();
                            let active = current_tab == *tab;
                            rsx! {
                                button {
                                    class: if active { "nav-btn active" } else { "nav-btn" },
                                    onclick: move |_| active_tab.set(t.clone()),
                                    "{label}"
                                }
                            }
                        }
                    }
                }

                span { class: if is_mongo { "db-pill mongo" } else { "db-pill local" },
                    if is_mongo { "MongoDB Atlas" } else { "Mode Lokal" }
                }
            }

            // Main Content
            main { class: "main-container",
                match current_tab {
                    ActiveTab::Home => rsx! {
                        HomeView { ptns, prodis, alumni, active_tab }
                    },
                    ActiveTab::Rasionalisasi => rsx! {
                        RasionalisasiView { schools, prodis, alumni, weights, selected_prodi_for_rasio }
                    },
                    ActiveTab::Ptn => rsx! {
                        PtnDirectoryView { ptns, prodis, alumni, selected_prodi_for_rasio, active_tab }
                    },
                    ActiveTab::Bandingkan => rsx! {
                        BandingkanView { prodis, alumni, weights }
                    },
                    ActiveTab::Alumni => rsx! {
                        AlumniView { prodis, alumni, mongo }
                    },
                    ActiveTab::Admin => rsx! {
                        AdminView { alumni, weights, mongo }
                    },
                }
            }

            // Tablet / Mobile Bottom Navigation
            nav { class: "bottom-nav",
                for (tab, label) in nav_items.iter() {
                    {
                        let t = tab.clone();
                        let active = current_tab == *tab;
                        rsx! {
                            button {
                                class: if active { "active" } else { "" },
                                onclick: move |_| active_tab.set(t.clone()),
                                "{label}"
                            }
                        }
                    }
                }
            }
        }
    }
}
