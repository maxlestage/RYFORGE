//! The languages of the site (English, French, Spanish) and every text. The language
//! of a page comes from its URL (`/en/`, `/fr/`, `/es/`).
//!
//! Each language is a [`Texts`] constant: forgetting a translation is a compile error.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lang {
    En,
    Fr,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::Fr, Lang::Es];

    pub fn code(self) -> &'static str {
        self.pick(["en", "fr", "es"])
    }

    pub fn name(self) -> &'static str {
        self.pick(["English", "Français", "Español"])
    }

    pub fn locale(self) -> &'static str {
        self.pick(["en_US", "fr_FR", "es_ES"])
    }

    /// The value of this language among `[en, fr, es]`.
    pub fn pick<T: Copy>(self, values: [T; 3]) -> T {
        values[match self {
            Lang::En => 0,
            Lang::Fr => 1,
            Lang::Es => 2,
        }]
    }

    pub fn parse(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    /// The language of a tag such as `fr-CA` or `es`.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        Lang::parse(&tag.trim().get(..2)?.to_ascii_lowercase())
    }

    pub fn texts(self) -> &'static Texts {
        self.pick([&EN, &FR, &ES])
    }
}

/// The preferred language of an `Accept-Language` header (English by default).
pub fn pick_lang(header: &str) -> Lang {
    let mut ranked: Vec<(Lang, f32)> = header
        .split(',')
        .filter_map(|part| {
            let mut pieces = part.trim().split(";q=");
            let lang = Lang::from_tag(pieces.next()?)?;
            let q = pieces
                .next()
                .and_then(|q| q.trim().parse().ok())
                .unwrap_or(1.0);
            Some((lang, q))
        })
        .filter(|(_, q)| *q > 0.0)
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranked.first().map_or(Lang::En, |r| r.0)
}

/// A title and its text.
pub struct Item {
    pub title: &'static str,
    pub text: &'static str,
}

const fn item(title: &'static str, text: &'static str) -> Item {
    Item { title, text }
}

/// A group of capabilities: a title, a sentence and its points.
pub struct Group {
    pub title: &'static str,
    pub text: &'static str,
    pub points: [&'static str; 6],
}

pub struct Texts {
    // ----- Head, navigation ----------------------------------------------------------
    pub meta_title: &'static str,
    pub meta_description: &'static str,
    pub og_alt: &'static str,
    pub skip: &'static str,
    pub nav_aria: &'static str,
    pub nav: [&'static str; 5],
    pub brand_aria: &'static str,
    pub menu: &'static str,
    pub lang_aria: &'static str,
    pub status: &'static str,
    pub loader: &'static str,

    // ----- Hero ----------------------------------------------------------------------
    pub hero_kicker: &'static str,
    /// The slogan, one word per line of the title: Build. Package. Deploy.
    pub hero_title: [&'static str; 3],
    pub hero_lead: &'static str,
    pub hero_sub: &'static str,
    pub hero_primary: &'static str,
    pub hero_secondary: &'static str,
    pub hero_scroll: &'static str,
    pub hero_chips: [&'static str; 3],
    pub hero_tap: &'static str,
    pub marquee: [&'static str; 10],

    // ----- 01 Overview ---------------------------------------------------------------
    pub overview_label: &'static str,
    pub overview_title: &'static str,
    pub overview_lead: &'static str,
    pub overview_text: &'static str,
    pub overview_quote: &'static str,
    pub pillars: [Item; 3],

    // ----- 02 Pipeline ---------------------------------------------------------------
    pub pipeline_label: &'static str,
    pub pipeline_title: &'static str,
    pub pipeline_lead: &'static str,
    pub stages: [Item; 5],

    // ----- 03 Features ---------------------------------------------------------------
    pub features_label: &'static str,
    pub features_title: &'static str,
    pub features_lead: &'static str,
    pub groups: [Group; 5],

    // ----- Numbers -------------------------------------------------------------------
    pub numbers: [&'static str; 4],

    // ----- 04 Architecture -----------------------------------------------------------
    pub arch_label: &'static str,
    pub arch_title: &'static str,
    pub arch_lead: &'static str,
    pub arch_app: Item,
    pub arch_engine: Item,
    pub arch_modules: [Item; 4],
    pub arch_ready: Item,
    pub arch_platform: Item,

    // ----- 05 Heroku -----------------------------------------------------------------
    pub heroku_label: &'static str,
    pub heroku_title: &'static str,
    pub heroku_lead: &'static str,
    pub heroku_points: [&'static str; 7],
    pub cnb_title: &'static str,
    pub cnb_text: &'static str,

    // ----- 06 Security ---------------------------------------------------------------
    pub security_label: &'static str,
    pub security_title: &'static str,
    pub security_lead: &'static str,
    pub security_points: [Item; 7],

    // ----- 07 Developer experience ---------------------------------------------------
    pub dx_label: &'static str,
    pub dx_title: &'static str,
    pub dx_lead: &'static str,
    pub dx_steps: [Item; 3],
    pub term_title: &'static str,
    pub term_replay: &'static str,
    pub term_note: &'static str,
    /// The build log after the command, line by line.
    pub term_log: [&'static str; 7],

    // ----- 08 Repository -------------------------------------------------------------
    pub repo_label: &'static str,
    pub repo_title: &'static str,
    pub repo_lead: &'static str,
    pub repo_note: &'static str,
    /// What each folder holds, in the order of the tree.
    pub repo_desc: [&'static str; 15],

    // ----- 09 Roadmap ----------------------------------------------------------------
    pub roadmap_label: &'static str,
    pub roadmap_title: &'static str,
    pub roadmap_lead: &'static str,
    pub roadmap_tag: &'static str,
    pub extensions: [Item; 6],
    pub roadmap_note: &'static str,

    // ----- 10 Identity ---------------------------------------------------------------
    pub id_label: &'static str,
    pub id_title: &'static str,
    pub id_lead: &'static str,
    pub id_rows: [&'static str; 6],
    pub id_values: [&'static str; 4],
    pub goal_title: &'static str,
    pub goal_text: &'static str,

    // ----- Call to action ------------------------------------------------------------
    pub cta_title: &'static str,
    pub cta_text: &'static str,
    pub cta_primary: &'static str,
    pub cta_secondary: &'static str,

    // ----- Footer --------------------------------------------------------------------
    pub footer_cta: &'static str,
    pub footer_tagline: &'static str,
    pub copy: &'static str,
    pub copied: &'static str,
    pub footer_cols: [&'static str; 4],
    pub footer_resources: [&'static str; 5],
    pub footer_project: [&'static str; 5],
    pub footer_ecosystem: &'static str,
    pub footer_ecosystem_text: &'static str,
    pub footer_projects: [&'static str; 4],
    pub footer_here: &'static str,
    pub footer_built: &'static str,
    pub footer_pwa_title: &'static str,
    pub footer_pwa_text: &'static str,
    pub footer_lang: &'static str,
    pub footer_by: &'static str,
    pub footer_crafted: &'static str,
    pub footer_rights: &'static str,
    pub footer_privacy: &'static str,
    pub footer_made: &'static str,
    pub totop: &'static str,
    pub totop_aria: &'static str,

    // ----- Not found, language picker ------------------------------------------------
    pub nf_title: &'static str,
    pub nf_text: &'static str,
    pub nf_back: &'static str,
    pub pick_title: &'static str,
}

pub const EN: Texts = Texts {
    meta_title: "RYFORGE — Build. Package. Deploy. The official Rythme buildpack",
    meta_description: "RYFORGE is the official buildpack and deployment infrastructure for the Rythme programming language: detection, compilation, dependencies, runtime and deployment on Heroku.",
    og_alt: "RYFORGE: Build. Package. Deploy. The official buildpack of the Rythme language.",
    skip: "Skip to content",
    nav_aria: "Main navigation",
    nav: [
        "Overview",
        "Pipeline",
        "Features",
        "Architecture",
        "Roadmap",
    ],
    brand_aria: "RYFORGE, home",
    menu: "Menu",
    lang_aria: "Language",
    status: "v0.1 · available",
    loader: "Heating the forge",

    hero_kicker: "Official Rythme tooling",
    hero_title: ["Build.", "Package.", "Deploy."],
    hero_lead: "The official buildpack and deployment infrastructure for the Rythme programming language.",
    hero_sub: "Forge your Rythme applications. Deploy them anywhere.",
    hero_primary: "Discover RYFORGE",
    hero_secondary: "Follow on GitHub",
    hero_scroll: "Scroll",
    hero_chips: [
        "Heroku buildpack",
        "Cloud Native ready",
        "Zero manual setup",
    ],
    hero_tap: "Tap the forge",
    marquee: [
        "Detect", "Resolve", "Compile", "Cache", "Optimize", "Package", "Release", "Deploy",
        "Heroku", "Rythme",
    ],

    overview_label: "Overview",
    overview_title: "Your Rythme project goes in. A production app comes out.",
    overview_lead: "RYFORGE is the official buildpack of the Rythme programming language. It lets developers build, compile, prepare and deploy their Rythme applications on Heroku with ease.",
    overview_text: "It recognizes a Rythme project on its own, detects its configuration, installs or selects the dependencies it needs, prepares its runtime environment and produces an application ready for production.",
    overview_quote: "You bring your Rythme project. RYFORGE takes care of the rest.",
    pillars: [
        item(
            "Recognize",
            "Finds a Rythme project, its language version, its configuration file, its entry point and its type.",
        ),
        item(
            "Prepare",
            "Installs the libraries, resolves the versions, prepares the runtime and the environment variables.",
        ),
        item(
            "Produce",
            "Compiles, optimizes and caches, then hands Heroku an application ready to launch.",
        ),
    ],

    pipeline_label: "Pipeline",
    pipeline_title: "From a git push to production, in five strikes of the hammer.",
    pipeline_lead: "Every step of preparing an application is automated, in order, with clear logs at each stage.",
    stages: [
        item(
            "Detect",
            "The project is identified: language version, configuration, entry point.",
        ),
        item(
            "Resolve",
            "Direct and transitive dependencies are resolved and checked for compatibility.",
        ),
        item(
            "Compile",
            "The right compiler version builds an optimized application.",
        ),
        item(
            "Cache",
            "Packages and artifacts are kept for the next build, which goes faster.",
        ),
        item(
            "Release",
            "The launch command is detected and the app starts on Heroku.",
        ),
    ],

    features_label: "Features",
    features_title: "Everything a Rythme application needs to reach production.",
    features_lead: "Five families of capabilities, designed to work without manual configuration.",
    groups: [
        Group {
            title: "Automatic detection",
            text: "RYFORGE knows what it is building before it builds.",
            points: [
                "Identifies Rythme projects",
                "Detects the language version",
                "Finds the configuration file",
                "Detects the application entry point",
                "Recognizes the project type",
                "Detects the required dependencies",
            ],
        },
        Group {
            title: "Compilation & build",
            text: "Reproducible builds, ready for production.",
            points: [
                "Compiles Rythme applications automatically",
                "Manages several compiler versions",
                "Resolves dependencies",
                "Caches reusable elements",
                "Optimizes the generated artifacts",
                "Reports compilation errors clearly",
            ],
        },
        Group {
            title: "Dependency management",
            text: "The right libraries, in the right versions.",
            points: [
                "Installs Rythme libraries automatically",
                "Resolves versions",
                "Handles direct and transitive dependencies",
                "Caches packages",
                "Checks compatibility",
                "Private dependencies, if the package manager allows them",
            ],
        },
        Group {
            title: "Runtime environment",
            text: "An application that starts the way Heroku expects.",
            points: [
                "Prepares the Rythme runtime",
                "Configures environment variables",
                "Manages application startup",
                "Detects the launch command",
                "Manages application processes",
                "Honors Heroku's port and signal conventions",
            ],
        },
        Group {
            title: "Production optimization",
            text: "Faster builds, lighter applications.",
            points: [
                "Optimized compilation",
                "Removes unneeded files",
                "Smart caching",
                "Reuses artifacts",
                "Shorter build times",
                "Manages production environments",
            ],
        },
    ],

    numbers: [
        "core engine modules",
        "command to deploy",
        "manual steps",
        "planned extensions",
    ],

    arch_label: "Architecture",
    arch_title: "A modular engine, one piece per responsibility.",
    arch_lead: "Each module does one thing well and can evolve on its own. Together, they turn source code into a deployable application.",
    arch_app: item("Rythme application", "Source code and configuration"),
    arch_engine: item("RYFORGE", "The main buildpack engine"),
    arch_modules: [
        item("Detector", "Project detection"),
        item("Builder", "Compilation"),
        item("Dependency Manager", "Dependencies"),
        item("Runtime Manager", "Execution"),
    ],
    arch_ready: item(
        "Application ready to deploy",
        "Optimized, cached, launchable",
    ),
    arch_platform: item("Heroku production environment", "Dynos, ports, signals"),

    heroku_label: "Heroku compatibility",
    heroku_title: "Built for the Heroku buildpack system.",
    heroku_lead: "RYFORGE follows the buildpack lifecycle that Heroku expects, from detection to launch.",
    heroku_points: [
        "The detection cycle (detect)",
        "The build cycle (build)",
        "Environment preparation",
        "Generation of the required metadata",
        "Cache management",
        "Heroku's launch mechanisms",
        "The architectures the platform supports, as far as the Rythme runtime allows",
    ],
    cnb_title: "Cloud Native Buildpacks",
    cnb_text: "Compatibility with Cloud Native Buildpacks is planned, for an architecture that moves easily to other platforms.",

    security_label: "Security & reliability",
    security_title: "Trust every build.",
    security_lead: "Security is not an option added at the end: it is part of every step of the forge.",
    security_points: [
        item("Integrity", "Dependency integrity is verified."),
        item("Versions", "Compiler versions are validated."),
        item(
            "Isolation",
            "Build steps are isolated as far as the platform allows.",
        ),
        item("Secrets", "Environment variables are handled securely."),
        item("Checks", "Project files are verified."),
        item("Clear errors", "Error messages that explain what to fix."),
        item(
            "Detailed logs",
            "Every step leaves a trace, to make diagnosis easy.",
        ),
    ],

    dx_label: "Developer experience",
    dx_title: "One command. RYFORGE does the rest.",
    dx_lead: "Using it must stay extremely simple: developers should never have to configure each step by hand.",
    dx_steps: [
        item("Push", "git push heroku main, as with any Heroku app."),
        item(
            "Forge",
            "RYFORGE detects, prepares and compiles the project.",
        ),
        item("Live", "The result is ready for deployment, logs included."),
    ],
    term_title: "terminal — my-rythme-app",
    term_replay: "Replay",
    term_note: "The log of a real build on Heroku, shortened.",
    term_log: [
        "-----> RYFORGE · Rythme application detected",
        "-----> Installing Rythme (v1.2.0) · SHA-256 verified",
        "-----> Resolving dependencies (cache restored)",
        "-----> Checking the program (rythme check)",
        "-----> Preparing the runtime",
        "       Launch command detected: web: rythme run",
        "       Build succeeded ✓ — application ready",
    ],

    repo_label: "Repository",
    repo_title: "An organization ready to grow.",
    repo_lead: "The initial structure separates every responsibility of the engine, its tests and its documentation.",
    repo_note: "The structure aimed at: today, each module is a file of lib/ (detector.sh, compiler.sh…), run by bin/compile.",
    repo_desc: [
        "the engine",
        "project detection",
        "build orchestration",
        "Rythme compilers",
        "dependency resolution",
        "runtime preparation",
        "smart caching",
        "project configuration",
        "detailed logs",
        "unit, integration, fixtures",
        "installation, configuration, deployment, troubleshooting",
        "sample Rythme applications",
        "maintenance scripts",
        "presentation of the project",
        "history of the versions",
    ],

    roadmap_label: "Roadmap",
    roadmap_title: "Beyond the buildpack: an infrastructure.",
    roadmap_lead: "RYFORGE can grow, step by step, into a wider build and deployment infrastructure.",
    roadmap_tag: "Future direction",
    extensions: [
        item("RYFORGE CLI", "A command-line tool."),
        item("RYFORGE Cloud", "A remote build infrastructure."),
        item(
            "RYFORGE Cache",
            "A shared cache of dependencies and builds.",
        ),
        item("RYFORGE Registry", "A registry of components and packages."),
        item("RYFORGE Analytics", "Insights into builds."),
        item(
            "RYFORGE Multi-Platform",
            "Support for other deployment platforms.",
        ),
    ],
    roadmap_note: "These extensions are future directions, not features assumed to be available already.",

    id_label: "Identity",
    id_title: "RYFORGE at a glance.",
    id_lead: "The project card, as it stands in the specification.",
    id_rows: [
        "Name",
        "Category",
        "Target language",
        "Initial platform",
        "Positioning",
        "Slogan",
    ],
    id_values: [
        "Buildpack / Build & Deployment Infrastructure",
        "Rythme",
        "Heroku",
        "Official tool of the Rythme ecosystem",
    ],
    goal_title: "The final goal",
    goal_text: "RYFORGE must become the official reference for deploying applications written in Rythme. Not a mere script that compiles code: a true build and deployment infrastructure — reliable, fast, maintainable and built to evolve.",

    cta_title: "Ready to forge?",
    cta_text: "RYFORGE is built in the open: deploy your first Rythme app on Heroku, and discover the language it is made for.",
    cta_primary: "Follow RYFORGE on GitHub",
    cta_secondary: "Discover Rythme",

    footer_cta: "Forge your Rythme applications.",
    footer_tagline: "The official buildpack and deployment infrastructure for the Rythme programming language.",
    copy: "Copy",
    copied: "Copied",
    footer_cols: ["Explore", "Ecosystem", "Resources", "Project"],
    footer_resources: [
        "Heroku buildpack API",
        "Cloud Native Buildpacks",
        "emk/rust buildpack",
        "Heroku Dev Center",
        "The Rust language",
    ],
    footer_project: [
        "Source code",
        "Issues",
        "Commits",
        "GitHub Pages mirror",
        "Built with Paquets",
    ],
    footer_ecosystem: "The Rythme ecosystem",
    footer_ecosystem_text: "RYFORGE belongs to a family of tools designed to work together.",
    footer_projects: [
        "The simple, purely functional language, with help everywhere.",
        "The registry: search, add and publish Rythme packages.",
        "Build. Package. Deploy. The official buildpack.",
        "The full-stack Rust framework this website is built with.",
    ],
    footer_here: "You are here",
    footer_built: "This website is written in Rust only",
    footer_pwa_title: "Install the app",
    footer_pwa_text: "This site is a PWA: add it to your home screen and read it offline.",
    footer_lang: "Language",
    footer_by: "Designed and developed by",
    footer_crafted: "Crafted in Rust, in France.",
    footer_rights: "© 2026 Maxime Nathan Lestage. All rights reserved.",
    footer_privacy: "No tracking, no ads, no analytics.",
    footer_made: "Forged with Rust, Paquets and WebAssembly",
    totop: "BACK TO TOP • BACK TO TOP •",
    totop_aria: "Back to top",

    nf_title: "This page was never forged.",
    nf_text: "The address does not lead anywhere. The forge, however, is still hot.",
    nf_back: "Back to the home page",
    pick_title: "Choose your language",
};

pub const FR: Texts = Texts {
    meta_title: "RYFORGE — Construire. Empaqueter. Déployer. Le buildpack officiel de Rythme",
    meta_description: "RYFORGE est le buildpack et l'infrastructure de déploiement officiels du langage de programmation Rythme : détection, compilation, dépendances, exécution et déploiement sur Heroku.",
    og_alt: "RYFORGE : Construire. Empaqueter. Déployer. Le buildpack officiel du langage Rythme.",
    skip: "Aller au contenu",
    nav_aria: "Navigation principale",
    nav: [
        "Présentation",
        "Pipeline",
        "Fonctionnalités",
        "Architecture",
        "Évolutions",
    ],
    brand_aria: "RYFORGE, accueil",
    menu: "Menu",
    lang_aria: "Langue",
    status: "v0.1 · disponible",
    loader: "La forge chauffe",

    hero_kicker: "Outillage officiel de Rythme",
    hero_title: ["Construire.", "Empaqueter.", "Déployer."],
    hero_lead: "Le buildpack et l'infrastructure de déploiement officiels du langage de programmation Rythme.",
    hero_sub: "Forgez vos applications Rythme. Déployez-les partout.",
    hero_primary: "Découvrir RYFORGE",
    hero_secondary: "Suivre sur GitHub",
    hero_scroll: "Défiler",
    hero_chips: [
        "Buildpack Heroku",
        "Prêt pour Cloud Native",
        "Aucune configuration manuelle",
    ],
    hero_tap: "Touchez la forge",
    marquee: [
        "Détecter",
        "Résoudre",
        "Compiler",
        "Mettre en cache",
        "Optimiser",
        "Empaqueter",
        "Publier",
        "Déployer",
        "Heroku",
        "Rythme",
    ],

    overview_label: "Présentation générale",
    overview_title: "Votre projet Rythme entre. Une application de production en sort.",
    overview_lead: "RYFORGE est le buildpack officiel du langage de programmation Rythme. Il permet aux développeurs de construire, compiler, préparer et déployer facilement leurs applications Rythme sur Heroku.",
    overview_text: "Il reconnaît seul un projet Rythme, détecte sa configuration, installe ou sélectionne les dépendances nécessaires, prépare son environnement d'exécution et génère une application prête à être mise en production.",
    overview_quote: "Le développeur fournit son projet Rythme. RYFORGE s'occupe du reste.",
    pillars: [
        item(
            "Reconnaître",
            "Identifie un projet Rythme, la version du langage, son fichier de configuration, son point d'entrée et son type.",
        ),
        item(
            "Préparer",
            "Installe les bibliothèques, résout les versions, prépare le runtime et les variables d'environnement.",
        ),
        item(
            "Produire",
            "Compile, optimise et met en cache, puis remet à Heroku une application prête à démarrer.",
        ),
    ],

    pipeline_label: "Pipeline",
    pipeline_title: "Du git push à la production, en cinq coups de marteau.",
    pipeline_lead: "Chaque étape de la préparation d'une application est automatisée, dans l'ordre, avec des logs clairs à chaque étape.",
    stages: [
        item(
            "Détecter",
            "Le projet est identifié : version du langage, configuration, point d'entrée.",
        ),
        item(
            "Résoudre",
            "Les dépendances directes et indirectes sont résolues et leur compatibilité vérifiée.",
        ),
        item(
            "Compiler",
            "La bonne version du compilateur construit une application optimisée.",
        ),
        item(
            "Mettre en cache",
            "Paquets et artefacts sont conservés pour la construction suivante, plus rapide.",
        ),
        item(
            "Publier",
            "La commande de lancement est détectée et l'application démarre sur Heroku.",
        ),
    ],

    features_label: "Fonctionnalités",
    features_title: "Tout ce dont une application Rythme a besoin pour aller en production.",
    features_lead: "Cinq familles de capacités, pensées pour fonctionner sans configuration manuelle.",
    groups: [
        Group {
            title: "Détection automatique",
            text: "RYFORGE sait ce qu'il construit avant de construire.",
            points: [
                "Identification des projets Rythme",
                "Détection de la version du langage",
                "Identification du fichier de configuration",
                "Détection du point d'entrée de l'application",
                "Reconnaissance du type de projet",
                "Détection des dépendances nécessaires",
            ],
        },
        Group {
            title: "Compilation et construction",
            text: "Des constructions reproductibles, prêtes pour la production.",
            points: [
                "Compilation automatique des applications Rythme",
                "Gestion des différentes versions du compilateur",
                "Résolution des dépendances",
                "Mise en cache des éléments réutilisables",
                "Optimisation des artefacts générés",
                "Gestion claire des erreurs de compilation",
            ],
        },
        Group {
            title: "Gestion des dépendances",
            text: "Les bonnes bibliothèques, dans les bonnes versions.",
            points: [
                "Installation automatique des bibliothèques Rythme",
                "Résolution des versions",
                "Dépendances directes et indirectes",
                "Mise en cache des paquets",
                "Vérification de compatibilité",
                "Dépendances privées, si le gestionnaire de paquets le permet",
            ],
        },
        Group {
            title: "Environnement d'exécution",
            text: "Une application qui démarre comme Heroku l'attend.",
            points: [
                "Préparation du runtime Rythme",
                "Configuration des variables d'environnement",
                "Gestion du démarrage des applications",
                "Détection de la commande de lancement",
                "Gestion des processus applicatifs",
                "Ports et signaux conformes à Heroku",
            ],
        },
        Group {
            title: "Optimisation de production",
            text: "Des constructions plus rapides, des applications plus légères.",
            points: [
                "Compilation optimisée",
                "Réduction des fichiers inutiles",
                "Mise en cache intelligente",
                "Réutilisation des artefacts",
                "Réduction du temps de construction",
                "Gestion des environnements de production",
            ],
        },
    ],

    numbers: [
        "modules au cœur du moteur",
        "commande pour déployer",
        "étape manuelle",
        "extensions envisagées",
    ],

    arch_label: "Architecture technique",
    arch_title: "Un moteur modulaire, une pièce par responsabilité.",
    arch_lead: "Chaque module fait une chose et la fait bien, et peut évoluer seul. Ensemble, ils transforment le code source en application déployable.",
    arch_app: item("Application Rythme", "Code source et configuration"),
    arch_engine: item("RYFORGE", "Moteur principal du buildpack"),
    arch_modules: [
        item("Detector", "Détection du projet"),
        item("Builder", "Compilation"),
        item("Dependency Manager", "Dépendances"),
        item("Runtime Manager", "Exécution"),
    ],
    arch_ready: item(
        "Application prête à être déployée",
        "Optimisée, en cache, prête à démarrer",
    ),
    arch_platform: item(
        "Environnement de production Heroku",
        "Dynos, ports, signaux",
    ),

    heroku_label: "Compatibilité Heroku",
    heroku_title: "Conçu pour le système de buildpacks de Heroku.",
    heroku_lead: "RYFORGE suit le cycle de vie des buildpacks qu'attend Heroku, de la détection au lancement.",
    heroku_points: [
        "Le cycle de détection (detect)",
        "La construction (build)",
        "La préparation de l'environnement",
        "La génération des métadonnées nécessaires",
        "La gestion des caches",
        "Les mécanismes de lancement de Heroku",
        "Les architectures prises en charge par la plateforme, selon les possibilités du runtime Rythme",
    ],
    cnb_title: "Cloud Native Buildpacks",
    cnb_text: "La compatibilité avec les Cloud Native Buildpacks est prévue, pour une architecture facilement portable vers d'autres plateformes.",

    security_label: "Sécurité et fiabilité",
    security_title: "Chaque construction, digne de confiance.",
    security_lead: "La sécurité n'est pas une option ajoutée à la fin : elle fait partie de chaque étape de la forge.",
    security_points: [
        item("Intégrité", "Vérification de l'intégrité des dépendances."),
        item("Versions", "Validation des versions du compilateur."),
        item(
            "Isolation",
            "Isolation des étapes de construction selon les capacités de la plateforme.",
        ),
        item(
            "Secrets",
            "Gestion sécurisée des variables d'environnement.",
        ),
        item("Contrôles", "Vérification des fichiers du projet."),
        item(
            "Erreurs claires",
            "Des messages d'erreur compréhensibles, qui expliquent quoi corriger.",
        ),
        item(
            "Logs détaillés",
            "Chaque étape laisse une trace, pour faciliter le diagnostic.",
        ),
    ],

    dx_label: "Expérience développeur",
    dx_title: "Une commande. RYFORGE fait le reste.",
    dx_lead: "L'utilisation doit rester extrêmement simple : le développeur ne doit pas avoir à configurer manuellement chaque étape.",
    dx_steps: [
        item(
            "Pousser",
            "git push heroku main, comme pour n'importe quelle application Heroku.",
        ),
        item("Forger", "RYFORGE détecte, prépare et compile le projet."),
        item(
            "En ligne",
            "Le résultat est prêt pour le déploiement, logs compris.",
        ),
    ],
    term_title: "terminal — mon-app-rythme",
    term_replay: "Rejouer",
    term_note: "Le log d'un vrai build sur Heroku, abrégé et traduit.",
    term_log: [
        "-----> RYFORGE · application Rythme détectée",
        "-----> Installation de Rythme (v1.2.0) · SHA-256 vérifié",
        "-----> Résolution des dépendances (cache restauré)",
        "-----> Vérification du programme (rythme check)",
        "-----> Préparation de l'environnement d'exécution",
        "       Commande de lancement détectée : web: rythme run",
        "       Construction réussie ✓ — application prête",
    ],

    repo_label: "Organisation du dépôt",
    repo_title: "Une organisation prête à grandir.",
    repo_lead: "La structure initiale sépare chaque responsabilité du moteur, ses tests et sa documentation.",
    repo_note: "La structure visée : aujourd'hui, chaque module est un fichier de lib/ (detector.sh, compiler.sh…), lancé par bin/compile.",
    repo_desc: [
        "le moteur",
        "détection du projet",
        "orchestration de la construction",
        "compilateurs Rythme",
        "résolution des dépendances",
        "préparation du runtime",
        "mise en cache intelligente",
        "configuration du projet",
        "logs détaillés",
        "unitaires, intégration, fixtures",
        "installation, configuration, déploiement, dépannage",
        "applications Rythme d'exemple",
        "scripts de maintenance",
        "présentation du projet",
        "historique des versions",
    ],

    roadmap_label: "Évolutions futures",
    roadmap_title: "Au-delà du buildpack : une infrastructure.",
    roadmap_lead: "RYFORGE pourra progressivement devenir une infrastructure de construction et de déploiement plus large.",
    roadmap_tag: "Piste d'évolution",
    extensions: [
        item("RYFORGE CLI", "Un outil en ligne de commande."),
        item(
            "RYFORGE Cloud",
            "Une infrastructure de compilation distante.",
        ),
        item(
            "RYFORGE Cache",
            "Un cache partagé des dépendances et des compilations.",
        ),
        item(
            "RYFORGE Registry",
            "Un registre de composants et de paquets.",
        ),
        item("RYFORGE Analytics", "L'analyse des constructions."),
        item(
            "RYFORGE Multi-Platform",
            "La prise en charge d'autres plateformes de déploiement.",
        ),
    ],
    roadmap_note: "Ces extensions sont des pistes d'évolution, pas des fonctionnalités supposées déjà disponibles.",

    id_label: "Fiche d'identité",
    id_title: "RYFORGE en un coup d'œil.",
    id_lead: "La carte du projet, telle que la décrit la spécification.",
    id_rows: [
        "Nom",
        "Catégorie",
        "Langage cible",
        "Plateforme initiale",
        "Positionnement",
        "Slogan",
    ],
    id_values: [
        "Buildpack / Build & Deployment Infrastructure",
        "Rythme",
        "Heroku",
        "Outil officiel de l'écosystème Rythme",
    ],
    goal_title: "L'objectif final",
    goal_text: "RYFORGE doit devenir la référence officielle pour déployer des applications développées en Rythme. Pas un simple script qui compile du code : une véritable infrastructure de construction et de déploiement, fiable, rapide, maintenable et évolutive.",

    cta_title: "Prêt à forger ?",
    cta_text: "RYFORGE se construit au grand jour : déployez votre première application Rythme sur Heroku, et découvrez le langage pour lequel il est fait.",
    cta_primary: "Suivre RYFORGE sur GitHub",
    cta_secondary: "Découvrir Rythme",

    footer_cta: "Forgez vos applications Rythme.",
    footer_tagline: "Le buildpack et l'infrastructure de déploiement officiels du langage de programmation Rythme.",
    copy: "Copier",
    copied: "Copié",
    footer_cols: ["Explorer", "Écosystème", "Ressources", "Projet"],
    footer_resources: [
        "API des buildpacks Heroku",
        "Cloud Native Buildpacks",
        "Buildpack emk/rust",
        "Heroku Dev Center",
        "Le langage Rust",
    ],
    footer_project: [
        "Code source",
        "Tickets",
        "Commits",
        "Miroir GitHub Pages",
        "Construit avec Paquets",
    ],
    footer_ecosystem: "L'écosystème Rythme",
    footer_ecosystem_text: "RYFORGE fait partie d'une famille d'outils pensés pour fonctionner ensemble.",
    footer_projects: [
        "Le langage simple et purement fonctionnel, avec de l'aide partout.",
        "Le registre : chercher, ajouter et publier des paquets Rythme.",
        "Construire. Empaqueter. Déployer. Le buildpack officiel.",
        "Le framework full-stack Rust avec lequel ce site est construit.",
    ],
    footer_here: "Vous êtes ici",
    footer_built: "Ce site est écrit uniquement en Rust",
    footer_pwa_title: "Installer l'application",
    footer_pwa_text: "Ce site est une PWA : ajoutez-le à votre écran d'accueil et lisez-le hors ligne.",
    footer_lang: "Langue",
    footer_by: "Conçu et développé par",
    footer_crafted: "Façonné en Rust, en France.",
    footer_rights: "© 2026 Maxime Nathan Lestage. Tous droits réservés.",
    footer_privacy: "Aucun traceur, aucune publicité, aucune mesure d'audience.",
    footer_made: "Forgé avec Rust, Paquets et WebAssembly",
    totop: "HAUT DE PAGE • HAUT DE PAGE •",
    totop_aria: "Revenir en haut de la page",

    nf_title: "Cette page n'a jamais été forgée.",
    nf_text: "Cette adresse ne mène nulle part. La forge, elle, est toujours chaude.",
    nf_back: "Retour à l'accueil",
    pick_title: "Choisissez votre langue",
};

pub const ES: Texts = Texts {
    meta_title: "RYFORGE — Construir. Empaquetar. Desplegar. El buildpack oficial de Rythme",
    meta_description: "RYFORGE es el buildpack y la infraestructura de despliegue oficiales del lenguaje de programación Rythme: detección, compilación, dependencias, ejecución y despliegue en Heroku.",
    og_alt: "RYFORGE: Construir. Empaquetar. Desplegar. El buildpack oficial del lenguaje Rythme.",
    skip: "Ir al contenido",
    nav_aria: "Navegación principal",
    nav: [
        "Presentación",
        "Pipeline",
        "Funciones",
        "Arquitectura",
        "Evolución",
    ],
    brand_aria: "RYFORGE, inicio",
    menu: "Menú",
    lang_aria: "Idioma",
    status: "v0.1 · disponible",
    loader: "Calentando la forja",

    hero_kicker: "Herramientas oficiales de Rythme",
    hero_title: ["Construir.", "Empaquetar.", "Desplegar."],
    hero_lead: "El buildpack y la infraestructura de despliegue oficiales del lenguaje de programación Rythme.",
    hero_sub: "Forja tus aplicaciones Rythme. Despliégalas en cualquier lugar.",
    hero_primary: "Descubrir RYFORGE",
    hero_secondary: "Seguir en GitHub",
    hero_scroll: "Desplazar",
    hero_chips: [
        "Buildpack de Heroku",
        "Listo para Cloud Native",
        "Sin configuración manual",
    ],
    hero_tap: "Toca la forja",
    marquee: [
        "Detectar",
        "Resolver",
        "Compilar",
        "Cachear",
        "Optimizar",
        "Empaquetar",
        "Publicar",
        "Desplegar",
        "Heroku",
        "Rythme",
    ],

    overview_label: "Presentación general",
    overview_title: "Tu proyecto Rythme entra. Una aplicación de producción sale.",
    overview_lead: "RYFORGE es el buildpack oficial del lenguaje de programación Rythme. Permite a los desarrolladores construir, compilar, preparar y desplegar fácilmente sus aplicaciones Rythme en Heroku.",
    overview_text: "Reconoce por sí solo un proyecto Rythme, detecta su configuración, instala o selecciona las dependencias necesarias, prepara su entorno de ejecución y genera una aplicación lista para producción.",
    overview_quote: "El desarrollador aporta su proyecto Rythme. RYFORGE se encarga del resto.",
    pillars: [
        item(
            "Reconocer",
            "Identifica un proyecto Rythme, la versión del lenguaje, su archivo de configuración, su punto de entrada y su tipo.",
        ),
        item(
            "Preparar",
            "Instala las bibliotecas, resuelve las versiones, prepara el runtime y las variables de entorno.",
        ),
        item(
            "Producir",
            "Compila, optimiza y guarda en caché, y entrega a Heroku una aplicación lista para arrancar.",
        ),
    ],

    pipeline_label: "Pipeline",
    pipeline_title: "Del git push a producción, en cinco golpes de martillo.",
    pipeline_lead: "Cada paso de la preparación de una aplicación está automatizado, en orden, con registros claros en cada etapa.",
    stages: [
        item(
            "Detectar",
            "Se identifica el proyecto: versión del lenguaje, configuración, punto de entrada.",
        ),
        item(
            "Resolver",
            "Las dependencias directas e indirectas se resuelven y se comprueba su compatibilidad.",
        ),
        item(
            "Compilar",
            "La versión correcta del compilador construye una aplicación optimizada.",
        ),
        item(
            "Cachear",
            "Paquetes y artefactos se conservan para la siguiente construcción, más rápida.",
        ),
        item(
            "Publicar",
            "Se detecta el comando de arranque y la aplicación se inicia en Heroku.",
        ),
    ],

    features_label: "Funciones",
    features_title: "Todo lo que una aplicación Rythme necesita para llegar a producción.",
    features_lead: "Cinco familias de capacidades, pensadas para funcionar sin configuración manual.",
    groups: [
        Group {
            title: "Detección automática",
            text: "RYFORGE sabe lo que construye antes de construir.",
            points: [
                "Identificación de proyectos Rythme",
                "Detección de la versión del lenguaje",
                "Identificación del archivo de configuración",
                "Detección del punto de entrada",
                "Reconocimiento del tipo de proyecto",
                "Detección de las dependencias necesarias",
            ],
        },
        Group {
            title: "Compilación y construcción",
            text: "Construcciones reproducibles, listas para producción.",
            points: [
                "Compilación automática de aplicaciones Rythme",
                "Gestión de varias versiones del compilador",
                "Resolución de dependencias",
                "Caché de los elementos reutilizables",
                "Optimización de los artefactos generados",
                "Errores de compilación explicados con claridad",
            ],
        },
        Group {
            title: "Gestión de dependencias",
            text: "Las bibliotecas correctas, en las versiones correctas.",
            points: [
                "Instalación automática de bibliotecas Rythme",
                "Resolución de versiones",
                "Dependencias directas e indirectas",
                "Caché de paquetes",
                "Comprobación de compatibilidad",
                "Dependencias privadas, si el gestor de paquetes lo permite",
            ],
        },
        Group {
            title: "Entorno de ejecución",
            text: "Una aplicación que arranca como Heroku espera.",
            points: [
                "Preparación del runtime de Rythme",
                "Configuración de las variables de entorno",
                "Gestión del arranque de las aplicaciones",
                "Detección del comando de arranque",
                "Gestión de los procesos de la aplicación",
                "Puertos y señales conformes a Heroku",
            ],
        },
        Group {
            title: "Optimización de producción",
            text: "Construcciones más rápidas, aplicaciones más ligeras.",
            points: [
                "Compilación optimizada",
                "Eliminación de archivos innecesarios",
                "Caché inteligente",
                "Reutilización de artefactos",
                "Menor tiempo de construcción",
                "Gestión de entornos de producción",
            ],
        },
    ],

    numbers: [
        "módulos en el núcleo",
        "comando para desplegar",
        "pasos manuales",
        "extensiones previstas",
    ],

    arch_label: "Arquitectura técnica",
    arch_title: "Un motor modular, una pieza por responsabilidad.",
    arch_lead: "Cada módulo hace una cosa y la hace bien, y puede evolucionar por sí solo. Juntos, convierten el código fuente en una aplicación desplegable.",
    arch_app: item("Aplicación Rythme", "Código fuente y configuración"),
    arch_engine: item("RYFORGE", "Motor principal del buildpack"),
    arch_modules: [
        item("Detector", "Detección del proyecto"),
        item("Builder", "Compilación"),
        item("Dependency Manager", "Dependencias"),
        item("Runtime Manager", "Ejecución"),
    ],
    arch_ready: item(
        "Aplicación lista para desplegar",
        "Optimizada, en caché, lista para arrancar",
    ),
    arch_platform: item("Entorno de producción de Heroku", "Dynos, puertos, señales"),

    heroku_label: "Compatibilidad con Heroku",
    heroku_title: "Diseñado para el sistema de buildpacks de Heroku.",
    heroku_lead: "RYFORGE sigue el ciclo de vida de los buildpacks que Heroku espera, de la detección al arranque.",
    heroku_points: [
        "El ciclo de detección (detect)",
        "La construcción (build)",
        "La preparación del entorno",
        "La generación de los metadatos necesarios",
        "La gestión de las cachés",
        "Los mecanismos de arranque de Heroku",
        "Las arquitecturas que admite la plataforma, según las posibilidades del runtime de Rythme",
    ],
    cnb_title: "Cloud Native Buildpacks",
    cnb_text: "Está prevista la compatibilidad con los Cloud Native Buildpacks, para una arquitectura fácilmente portable a otras plataformas.",

    security_label: "Seguridad y fiabilidad",
    security_title: "Cada construcción, digna de confianza.",
    security_lead: "La seguridad no es una opción añadida al final: forma parte de cada paso de la forja.",
    security_points: [
        item(
            "Integridad",
            "Verificación de la integridad de las dependencias.",
        ),
        item("Versiones", "Validación de las versiones del compilador."),
        item(
            "Aislamiento",
            "Aislamiento de las etapas de construcción según las capacidades de la plataforma.",
        ),
        item("Secretos", "Gestión segura de las variables de entorno."),
        item("Controles", "Verificación de los archivos del proyecto."),
        item(
            "Errores claros",
            "Mensajes de error comprensibles, que explican qué corregir.",
        ),
        item(
            "Registros detallados",
            "Cada paso deja rastro, para facilitar el diagnóstico.",
        ),
    ],

    dx_label: "Experiencia de desarrollo",
    dx_title: "Un comando. RYFORGE hace el resto.",
    dx_lead: "El uso debe seguir siendo extremadamente sencillo: el desarrollador no debe configurar cada paso a mano.",
    dx_steps: [
        item(
            "Enviar",
            "git push heroku main, como con cualquier aplicación de Heroku.",
        ),
        item("Forjar", "RYFORGE detecta, prepara y compila el proyecto."),
        item(
            "En línea",
            "El resultado está listo para el despliegue, registros incluidos.",
        ),
    ],
    term_title: "terminal — mi-app-rythme",
    term_replay: "Repetir",
    term_note: "El log de un build real en Heroku, abreviado y traducido.",
    term_log: [
        "-----> RYFORGE · aplicación Rythme detectada",
        "-----> Instalando Rythme (v1.2.0) · SHA-256 verificado",
        "-----> Resolviendo dependencias (caché restaurada)",
        "-----> Verificando el programa (rythme check)",
        "-----> Preparando el entorno de ejecución",
        "       Comando de arranque detectado: web: rythme run",
        "       Construcción correcta ✓ — aplicación lista",
    ],

    repo_label: "Organización del repositorio",
    repo_title: "Una organización lista para crecer.",
    repo_lead: "La estructura inicial separa cada responsabilidad del motor, sus pruebas y su documentación.",
    repo_note: "La estructura prevista: hoy, cada módulo es un archivo de lib/ (detector.sh, compiler.sh…), que ejecuta bin/compile.",
    repo_desc: [
        "el motor",
        "detección del proyecto",
        "orquestación de la construcción",
        "compiladores de Rythme",
        "resolución de dependencias",
        "preparación del runtime",
        "caché inteligente",
        "configuración del proyecto",
        "registros detallados",
        "unitarias, integración, fixtures",
        "instalación, configuración, despliegue, solución de problemas",
        "aplicaciones Rythme de ejemplo",
        "scripts de mantenimiento",
        "presentación del proyecto",
        "historial de versiones",
    ],

    roadmap_label: "Evolución futura",
    roadmap_title: "Más allá del buildpack: una infraestructura.",
    roadmap_lead: "RYFORGE podrá convertirse poco a poco en una infraestructura de construcción y despliegue más amplia.",
    roadmap_tag: "Línea de evolución",
    extensions: [
        item("RYFORGE CLI", "Una herramienta de línea de comandos."),
        item(
            "RYFORGE Cloud",
            "Una infraestructura de compilación remota.",
        ),
        item(
            "RYFORGE Cache",
            "Una caché compartida de dependencias y compilaciones.",
        ),
        item("RYFORGE Registry", "Un registro de componentes y paquetes."),
        item("RYFORGE Analytics", "El análisis de las construcciones."),
        item(
            "RYFORGE Multi-Platform",
            "Soporte de otras plataformas de despliegue.",
        ),
    ],
    roadmap_note: "Estas extensiones son líneas de evolución, no funciones que se supongan ya disponibles.",

    id_label: "Ficha de identidad",
    id_title: "RYFORGE de un vistazo.",
    id_lead: "La ficha del proyecto, tal como la describe la especificación.",
    id_rows: [
        "Nombre",
        "Categoría",
        "Lenguaje objetivo",
        "Plataforma inicial",
        "Posicionamiento",
        "Eslogan",
    ],
    id_values: [
        "Buildpack / Build & Deployment Infrastructure",
        "Rythme",
        "Heroku",
        "Herramienta oficial del ecosistema Rythme",
    ],
    goal_title: "El objetivo final",
    goal_text: "RYFORGE debe convertirse en la referencia oficial para desplegar aplicaciones escritas en Rythme. No un simple script que compila código: una verdadera infraestructura de construcción y despliegue, fiable, rápida, mantenible y evolutiva.",

    cta_title: "¿Listo para forjar?",
    cta_text: "RYFORGE se construye a la vista de todos: despliega tu primera aplicación Rythme en Heroku y descubre el lenguaje para el que está hecho.",
    cta_primary: "Seguir RYFORGE en GitHub",
    cta_secondary: "Descubrir Rythme",

    footer_cta: "Forja tus aplicaciones Rythme.",
    footer_tagline: "El buildpack y la infraestructura de despliegue oficiales del lenguaje de programación Rythme.",
    copy: "Copiar",
    copied: "Copiado",
    footer_cols: ["Explorar", "Ecosistema", "Recursos", "Proyecto"],
    footer_resources: [
        "API de buildpacks de Heroku",
        "Cloud Native Buildpacks",
        "Buildpack emk/rust",
        "Heroku Dev Center",
        "El lenguaje Rust",
    ],
    footer_project: [
        "Código fuente",
        "Incidencias",
        "Commits",
        "Espejo en GitHub Pages",
        "Construido con Paquets",
    ],
    footer_ecosystem: "El ecosistema Rythme",
    footer_ecosystem_text: "RYFORGE forma parte de una familia de herramientas pensadas para funcionar juntas.",
    footer_projects: [
        "El lenguaje sencillo y puramente funcional, con ayuda en todas partes.",
        "El registro: buscar, añadir y publicar paquetes Rythme.",
        "Construir. Empaquetar. Desplegar. El buildpack oficial.",
        "El framework full-stack de Rust con el que está hecho este sitio.",
    ],
    footer_here: "Estás aquí",
    footer_built: "Este sitio está escrito solo en Rust",
    footer_pwa_title: "Instalar la aplicación",
    footer_pwa_text: "Este sitio es una PWA: añádelo a tu pantalla de inicio y léelo sin conexión.",
    footer_lang: "Idioma",
    footer_by: "Diseñado y desarrollado por",
    footer_crafted: "Hecho en Rust, en Francia.",
    footer_rights: "© 2026 Maxime Nathan Lestage. Todos los derechos reservados.",
    footer_privacy: "Sin rastreadores, sin publicidad, sin analítica.",
    footer_made: "Forjado con Rust, Paquets y WebAssembly",
    totop: "VOLVER ARRIBA • VOLVER ARRIBA •",
    totop_aria: "Volver arriba",

    nf_title: "Esta página nunca fue forjada.",
    nf_text: "Esta dirección no lleva a ninguna parte. La forja, en cambio, sigue caliente.",
    nf_back: "Volver al inicio",
    pick_title: "Elige tu idioma",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_preferred_language() {
        assert_eq!(pick_lang("fr-FR,fr;q=0.9,en;q=0.8"), Lang::Fr);
        assert_eq!(pick_lang("es-MX"), Lang::Es);
        assert_eq!(pick_lang("de-DE,en;q=0.5"), Lang::En);
        assert_eq!(pick_lang("de"), Lang::En);
        assert_eq!(pick_lang(""), Lang::En);
        assert_eq!(pick_lang("en;q=0.2,es;q=0.8"), Lang::Es);
    }

    #[test]
    fn every_language_has_its_code() {
        for lang in Lang::ALL {
            assert_eq!(Lang::parse(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_tag("FR-ca"), Some(Lang::Fr));
        assert_eq!(Lang::parse("de"), None);
    }
}
