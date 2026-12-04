//! Every page of the site, written with active (through Paquets' prelude).

use paquets::prelude::*;

use super::Site;
use crate::i18n::{Item, Lang, Texts};
use crate::icons::{icon, logo};
use crate::islands;
use crate::routes::{
    AUTHOR, PAGES_URL, PAQUETS, REPO, RYTHME, RYTHME_PACKAGES, base, home_href, home_path, link,
};

const FONTS: &str = "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500;600&family=Unbounded:wght@500;700;800&display=swap";

/// The sections of the home page, in the order of the navigation.
pub const SECTIONS: [&str; 5] = [
    "overview",
    "pipeline",
    "features",
    "architecture",
    "roadmap",
];

/// What a request needs to render a page.
pub struct Ctx<'a> {
    pub site: &'a Site,
    pub lang: Lang,
    /// Absolute origin of the site (with the base path), for canonical and Open
    /// Graph URLs, e.g. `https://maxlestage.github.io/RYFORGE`.
    pub origin: String,
    /// `false` on the "not found" page.
    pub found: bool,
}

impl Ctx<'_> {
    fn t(&self) -> &'static Texts {
        self.lang.texts()
    }

    fn home(&self, anchor: &str) -> String {
        home_href(self.lang, anchor)
    }
}

// ----- Small pieces -------------------------------------------------------------------

fn external(link: Element) -> Element {
    link.attr("target", "_blank").attr("rel", "noopener")
}

/// A button attracted by the cursor (`data-magnetic`, moved by the browser bundle),
/// with a light that sweeps across it.
fn button_link(href: &str, class: &str, text: &str, icon_name: &str) -> Element {
    a().class("btn magnetic")
        .class(class.to_owned())
        .href(href.to_owned())
        .attr("data-magnetic", "")
        .child(
            span()
                .class("btn__inner")
                .child(span().class("btn__text").child(roll(text)))
                .child(icon(icon_name)),
        )
        .child(span().class("btn__shine").attr("aria-hidden", "true"))
}

/// A text whose hover rolls a copy of itself up (`data-text`, CSS).
fn roll(text: &str) -> Element {
    span()
        .class("roll")
        .attr("data-text", text.to_owned())
        .child(span().text(text.to_owned()))
}

/// Each letter rises in turn (CSS); `offset` chains several lines.
fn split(text: &str, offset: usize) -> Element {
    let mut root = span()
        .class("split")
        .attr("aria-label", text.to_owned())
        .attr("role", "text");
    let mut start = offset;
    let words: Vec<&str> = text.split(' ').collect();
    for (w, word) in words.iter().enumerate() {
        let letters = (start..).zip(word.chars()).map(|(i, c)| {
            span()
                .class("ch")
                .attr("aria-hidden", "true")
                .style(format!("--i:{i}"))
                .text(c.to_string())
        });
        root = root.child(
            span()
                .class("word")
                .attr("aria-hidden", "true")
                .children(letters),
        );
        start += word.chars().count() + 1;
        if w + 1 < words.len() {
            root = root.text(" ");
        }
    }
    root
}

/// The heading of a section: number, label (scrambled when it appears), title and lead.
fn head(num: &str, label: &str, title: &str, lead: &str) -> Element {
    div()
        .class("head")
        .child(
            p().class("eyebrow")
                .attr("data-reveal", "")
                .child(span().class("eyebrow__num").text(num.to_owned()))
                .child(span().class("eyebrow__line").attr("aria-hidden", "true"))
                .child(
                    span()
                        .attr("data-scramble", label.to_owned())
                        .text(label.to_owned()),
                ),
        )
        .child(
            h2().class("head__title")
                .attr("data-reveal", "clip")
                .style("--d:80ms")
                .text(title.to_owned()),
        )
        .child(
            p().class("head__lead")
                .attr("data-reveal", "")
                .style("--d:180ms")
                .text(lead.to_owned()),
        )
}

/// A deterministic sequence of numbers between 0 and 1, for the decorations that look
/// random (the same on every render).
struct Seq(u32);

impl Seq {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.0 >> 8) / f64::from(1u32 << 24)
    }
}

/// Embers that rise and flicker (CSS), placed once by [`Seq`].
fn embers(count: usize, seed: u32) -> Element {
    let mut seq = Seq(seed);
    div()
        .class("embers")
        .attr("aria-hidden", "true")
        .children((0..count).map(|_| {
            let x = seq.next() * 100.0;
            let size = 2.0 + seq.next() * 4.0;
            let duration = 6.0 + seq.next() * 9.0;
            let delay = -seq.next() * 15.0;
            let drift = (seq.next() - 0.5) * 120.0;
            span().class("ember").style(format!(
                "--x:{x:.1}%;--s:{size:.1}px;--t:{duration:.1}s;--delay:{delay:.1}s;--drift:{drift:.0}px"
            ))
        }))
}

fn lang_switch(ctx: &Ctx<'_>) -> Element {
    let index = Lang::ALL.iter().position(|&l| l == ctx.lang).unwrap_or(0);
    div()
        .class("lang")
        .attr("role", "group")
        .attr("aria-label", ctx.t().lang_aria)
        .style(format!("--idx:{index}"))
        .child(icon("globe"))
        .child(span().class("lang__pill").attr("aria-hidden", "true"))
        .children(Lang::ALL.map(|l| {
            let link = a()
                .class("lang__btn")
                .href(home_href(l, ""))
                .attr("hreflang", l.code())
                .attr("lang", l.code())
                .attr("title", l.name())
                .text(l.code().to_uppercase());
            if l == ctx.lang {
                link.class("is-active").attr("aria-current", "true")
            } else {
                link
            }
        }))
}

/// `$ git push heroku main` with a copy button.
fn command(ctx: &Ctx<'_>, class: &str) -> Element {
    let t = ctx.t();
    div()
        .class("cmd")
        .class(class.to_owned())
        .child(
            span()
                .class("cmd__prompt")
                .attr("aria-hidden", "true")
                .text("$"),
        )
        .child(code().class("cmd__text").text(islands::COMMAND))
        .child(
            button()
                .class("cmd__copy")
                .attr("type", "button")
                .attr("data-copy", islands::COMMAND)
                .attr("data-copied", t.copied)
                .attr("aria-label", format!("{} : {}", t.copy, islands::COMMAND))
                .child(icon("copy"))
                .child(span().class("cmd__label").text(t.copy)),
        )
}

// ----- Layout ---------------------------------------------------------------------------

/// The page around `content`: head tags, navigation, footer, cursor, preloader.
fn layout(ctx: &Ctx<'_>, title: &str, description: &str, content: Element) -> Page {
    let t = ctx.t();
    let lang = ctx.lang;
    let mut seo = Seo::new()
        .site_name("RYFORGE")
        .base_url(ctx.origin.clone())
        .image("/assets/og-image.png")
        .meta_property("og:image:width", "1200")
        .meta_property("og:image:height", "630")
        .meta_property("og:image:alt", t.og_alt)
        .og_type("website")
        .locale(lang.locale())
        .meta_name("author", AUTHOR);
    if ctx.found {
        seo = seo.canonical(home_path(lang));
        for l in Lang::ALL {
            seo = seo.alternate(l.code(), home_path(l));
        }
        seo = seo
            .alternate("x-default", home_path(Lang::En))
            .json_ld(json_ld(ctx));
    } else {
        seo = seo.noindex(true);
    }
    let head = format!(
        r##"<meta name="color-scheme" content="dark"/><link rel="icon" href="{}" type="image/svg+xml"/><link rel="preconnect" href="https://fonts.googleapis.com"/><link rel="preconnect" href="https://fonts.gstatic.com" crossorigin=""/>"##,
        link("/assets/logo.svg"),
    );
    let root = div()
        .class("site")
        .attr("data-base", base())
        .child(a().class("skip").href("#main").text(t.skip))
        .child(div().class("progress").attr("aria-hidden", "true"))
        .child(loader(ctx))
        .child(cursor())
        .child(navbar(ctx))
        .child(mobile_menu(ctx))
        .child(content.id("main"))
        .child(site_footer(ctx))
        .child(div().class("grain").attr("aria-hidden", "true"));
    Page::new(title)
        .lang(lang.code())
        .description(description)
        .seo(seo)
        .plain()
        .view_transitions()
        .stylesheet(FONTS)
        .stylesheet(format!("{}?v={}", link("/site.css"), ctx.site.css_version))
        .head(head)
        .body(root)
}

/// The structured description of the project, for search engines.
fn json_ld(ctx: &Ctx<'_>) -> String {
    let t = ctx.t();
    let escape = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        r#"{{"@context":"https://schema.org","@type":"SoftwareApplication","name":"RYFORGE","applicationCategory":"DeveloperApplication","operatingSystem":"Heroku","description":"{}","url":"{}{}","inLanguage":"{}","author":{{"@type":"Person","name":"{AUTHOR}"}},"codeRepository":"{REPO}"}}"#,
        escape(t.meta_description),
        ctx.origin,
        home_path(ctx.lang),
        ctx.lang.code(),
    )
}

/// The preloader: the hammer strikes the anvil, sparks fly, the name rises letter by
/// letter, then a curtain opens. Pure CSS: it ends by itself, and the browser bundle
/// skips it on the next pages of a visit.
fn loader(ctx: &Ctx<'_>) -> Element {
    let mut seq = Seq(7);
    div()
        .class("loader")
        .attr("aria-hidden", "true")
        .child(
            div()
                .class("loader__inner")
                .child(
                    div()
                        .class("loader__forge")
                        .child(div().class("loader__glow"))
                        .child(div().class("loader__hammer").child(icon("hammer")))
                        .child(div().class("loader__anvil"))
                        .child(div().class("loader__sparks").children((0..14).map(|i| {
                            let angle = -170.0 + seq.next() * 160.0;
                            let distance = 50.0 + seq.next() * 70.0;
                            span().style(format!("--a:{angle:.0}deg;--r:{distance:.0}px;--i:{i}"))
                        }))),
                )
                .child(
                    div().class("loader__word").children(
                        "RYFORGE"
                            .chars()
                            .enumerate()
                            .map(|(i, c)| span().style(format!("--i:{i}")).text(c.to_string())),
                    ),
                )
                .child(div().class("loader__bar").child(span()))
                .child(div().class("loader__label").text(ctx.t().loader)),
        )
        .child(div().class("loader__curtain loader__curtain--top"))
        .child(div().class("loader__curtain loader__curtain--bottom"))
}

fn cursor() -> Element {
    div()
        .class("cursor")
        .attr("aria-hidden", "true")
        .child(div().class("cursor__dot"))
        .child(div().class("cursor__ring"))
}

fn brand(ctx: &Ctx<'_>, class: &str) -> Element {
    a().class(class.to_owned())
        .href(ctx.home(""))
        .attr("aria-label", ctx.t().brand_aria)
        .child(logo())
        .child(span().class("brand__word").text("RYFORGE"))
}

fn navbar(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    header()
        .class("nav")
        .id("nav")
        .child(brand(ctx, "nav__brand brand"))
        .child(
            nav()
                .class("nav__links")
                .attr("aria-label", t.nav_aria)
                .children(SECTIONS.iter().zip(t.nav).map(|(id, text)| {
                    a().class("nav__link")
                        .href(ctx.home(id))
                        .attr("data-spy", *id)
                        .child(roll(text))
                })),
        )
        .child(lang_switch(ctx))
        .child(
            external(
                a().class("nav__gh")
                    .href(REPO)
                    .attr("aria-label", "GitHub")
                    .attr("data-magnetic", ""),
            )
            .child(icon("github")),
        )
        .child(
            button()
                .class("nav__burger")
                .attr("type", "button")
                .attr("data-toggle-menu", "")
                .attr("aria-label", t.menu)
                .attr("aria-expanded", "false")
                .attr("aria-controls", "menu")
                .child(span())
                .child(span())
                .child(span()),
        )
}

fn mobile_menu(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    div()
        .class("menu")
        .id("menu")
        .child(div().class("menu__glow").attr("aria-hidden", "true"))
        .child(
            nav()
                .class("menu__links")
                .attr("aria-label", t.nav_aria)
                .children(
                    SECTIONS
                        .iter()
                        .zip(t.nav)
                        .enumerate()
                        .map(|(i, (id, text))| {
                            a().href(ctx.home(id))
                                .style(format!("--i:{i}"))
                                .child(span().class("menu__num").text(format!("0{}", i + 1)))
                                .child(span().class("menu__text").text(text))
                                .child(icon("arrow"))
                        }),
                ),
        )
        .child(
            div().class("menu__foot").child(lang_switch(ctx)).child(
                external(a().class("menu__gh").href(REPO))
                    .child(icon("github"))
                    .child(span().text("GitHub")),
            ),
        )
}

// ----- Home -----------------------------------------------------------------------------

pub fn home(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main()
        .class("home")
        .child(hero(ctx))
        .child(marquee(ctx))
        .child(overview(ctx))
        .child(pipeline(ctx))
        .child(features(ctx))
        .child(numbers(ctx))
        .child(architecture(ctx))
        .child(heroku(ctx))
        .child(security(ctx))
        .child(dx(ctx))
        .child(repository(ctx))
        .child(roadmap(ctx))
        .child(identity(ctx))
        .child(cta(ctx));
    layout(ctx, t.meta_title, t.meta_description, content)
}

fn hero(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let lines = t.hero_title;
    let mut offset = 0;
    // The longest word sizes the title, so that it fits the screen in every language
    // ("Empaqueter." is longer than "Package.").
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(8);
    let title = h1()
        .class("hero__title")
        .style(format!("--len:{longest}"))
        .attr("aria-label", format!("RYFORGE — {}", lines.join(" ")))
        .children(lines.iter().enumerate().map(|(i, line)| {
            let el = span()
                .class(if i == 2 {
                    "hero__line hero__line--hot"
                } else {
                    "hero__line"
                })
                .attr("aria-hidden", "true")
                .child(split(line, offset));
            offset += line.chars().count() + 2;
            el
        }));
    let chips = ["flame", "layers", "spark"];
    section()
        .class("hero")
        .id("top")
        .child(
            div()
                .class("hero__bg")
                .attr("aria-hidden", "true")
                .child(div().class("hero__grid"))
                .child(div().class("orb orb--1").attr("data-parallax", "0.25"))
                .child(div().class("orb orb--2").attr("data-parallax", "-0.15"))
                .child(div().class("orb orb--3").attr("data-parallax", "0.4"))
                .child(embers(36, 42))
                .child(div().class("hero__beam")),
        )
        .child(
            div()
                .class("hero__inner")
                .child(
                    p().class("status")
                        .child(span().class("status__dot").attr("aria-hidden", "true"))
                        .text(t.status),
                )
                .child(p().class("hero__kicker").text(t.hero_kicker))
                .child(title)
                .child(p().class("hero__lead").text(t.hero_lead))
                .child(p().class("hero__sub").text(t.hero_sub))
                .child(
                    div()
                        .class("hero__actions")
                        .child(button_link(
                            &ctx.home("overview"),
                            "btn--primary",
                            t.hero_primary,
                            "down",
                        ))
                        .child(external(button_link(
                            REPO,
                            "btn--ghost",
                            t.hero_secondary,
                            "github",
                        ))),
                )
                .child(
                    ul().class("chips")
                        .children(t.hero_chips.iter().zip(chips).enumerate().map(
                            |(i, (text, name))| {
                                li().class("chip")
                                    .style(format!("--i:{i}"))
                                    .child(icon(name))
                                    .text(*text)
                            },
                        )),
                ),
        )
        .child(forge_core(t))
        .child(
            a().class("hero__scroll")
                .href("#overview")
                .attr("aria-label", t.hero_scroll)
                .child(span().class("hero__mouse").attr("aria-hidden", "true"))
                .child(span().text(t.hero_scroll)),
        )
}

/// The forge core of the hero: the logo in rings that turn in 3D, with orbiting sparks.
/// A tap makes it throw sparks (browser bundle).
fn forge_core(t: &Texts) -> Element {
    div()
        .class("core-wrap")
        .child(
            div()
                .class("core")
                .attr("data-forge", "")
                .attr("aria-hidden", "true")
                .child(div().class("core__glow"))
                .child(div().class("core__ring core__ring--1"))
                .child(div().class("core__ring core__ring--2"))
                .child(div().class("core__ring core__ring--3"))
                .child(
                    div()
                        .class("core__orbit")
                        .child(span())
                        .child(span())
                        .child(span()),
                )
                .child(div().class("core__logo").child(logo()))
                .child(div().class("core__heat")),
        )
        .child(
            p().class("core__hint")
                .child(icon("spark"))
                .text(t.hero_tap),
        )
}

fn marquee(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let row = |reverse: bool| {
        let words = t.marquee.iter().chain(t.marquee.iter()).map(|w| {
            span()
                .class("marquee__item")
                .child(Node::from(*w))
                .child(span().class("marquee__star").text("✦"))
        });
        div()
            .class(if reverse {
                "marquee__row marquee__row--reverse"
            } else {
                "marquee__row"
            })
            .child(div().class("marquee__track").children(words))
    };
    div()
        .class("marquee")
        .attr("aria-hidden", "true")
        .child(row(false))
        .child(row(true))
}

fn overview(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons = ["radar", "plug", "rocket"];
    section()
        .class("section overview")
        .id("overview")
        .child(head(
            "01",
            t.overview_label,
            t.overview_title,
            t.overview_lead,
        ))
        .child(
            div()
                .class("overview__body")
                .child(
                    p().class("overview__text")
                        .attr("data-reveal", "")
                        .text(t.overview_text),
                )
                .child(
                    blockquote()
                        .class("quote")
                        .attr("data-reveal", "blur")
                        .child(
                            span()
                                .class("quote__mark")
                                .attr("aria-hidden", "true")
                                .text("“"),
                        )
                        .child(p().text(t.overview_quote)),
                ),
        )
        .child(
            div()
                .class("pillars")
                .children(t.pillars.iter().zip(icons).enumerate().map(
                    |(i, (Item { title, text }, name))| {
                        article()
                            .class("pillar card")
                            .attr("data-reveal", "")
                            .attr("data-tilt", "")
                            .style(format!("--d:{}ms", i * 120))
                            .child(span().class("card__light").attr("aria-hidden", "true"))
                            .child(span().class("pillar__num").text(format!("0{}", i + 1)))
                            .child(span().class("pillar__icon").child(icon(name)))
                            .child(h3().text(*title))
                            .child(p().text(*text))
                    },
                )),
        )
}

fn pipeline(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons = ["radar", "link", "cpu", "db", "rocket"];
    section()
        .class("section pipeline-section")
        .id("pipeline")
        .child(head(
            "02",
            t.pipeline_label,
            t.pipeline_title,
            t.pipeline_lead,
        ))
        .child(
            div()
                .class("pipeline")
                .attr("data-progress", "")
                .child(
                    div()
                        .class("pipeline__line")
                        .attr("aria-hidden", "true")
                        .child(span().class("pipeline__fill"))
                        .child(span().class("pipeline__spark")),
                )
                .child(
                    ol().class("pipeline__stages").children(
                        t.stages
                            .iter()
                            .zip(icons)
                            .enumerate()
                            .map(|(i, (stage, name))| {
                                li().class("stage")
                                    .attr("data-reveal", "")
                                    .attr("data-stage", i.to_string())
                                    .style(format!("--d:{}ms;--i:{i}", i * 90))
                                    .child(span().class("stage__node").child(icon(name)).child(
                                        span().class("stage__pulse").attr("aria-hidden", "true"),
                                    ))
                                    .child(
                                        div()
                                            .class("stage__body")
                                            .child(
                                                span()
                                                    .class("stage__step")
                                                    .text(format!("0{}", i + 1)),
                                            )
                                            .child(h3().text(stage.title))
                                            .child(p().text(stage.text)),
                                    )
                            }),
                    ),
                ),
        )
}

fn features(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons = ["radar", "hammer", "link", "plug", "gauge"];
    section()
        .class("section features-section")
        .id("features")
        .child(head(
            "03",
            t.features_label,
            t.features_title,
            t.features_lead,
        ))
        .child(
            div()
                .class("features")
                .children(
                    t.groups
                        .iter()
                        .zip(icons)
                        .enumerate()
                        .map(|(i, (group, name))| {
                            article()
                                .class("feature card")
                                .class(if i == 0 { "feature--wide" } else { "" })
                                .attr("data-reveal", "")
                                .attr("data-tilt", "")
                                .style(format!("--d:{}ms", (i % 2) * 120))
                                .child(span().class("card__light").attr("aria-hidden", "true"))
                                .child(span().class("card__border").attr("aria-hidden", "true"))
                                .child(
                                    div()
                                        .class("feature__head")
                                        .child(span().class("feature__icon").child(icon(name)))
                                        .child(
                                            span()
                                                .class("feature__num")
                                                .text(format!("0{}", i + 1)),
                                        ),
                                )
                                .child(h3().text(group.title))
                                .child(p().class("feature__text").text(group.text))
                                .child(ul().class("feature__points").children(
                                    group.points.iter().enumerate().map(|(j, point)| {
                                        li().style(format!("--j:{j}"))
                                            .child(icon("check"))
                                            .child(span().text(*point))
                                    }),
                                ))
                        }),
                ),
        )
}

fn numbers(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let values = [4, 1, 0, 6];
    div().class("numbers").child(embers(14, 99)).children(
        values
            .iter()
            .zip(t.numbers)
            .enumerate()
            .map(|(i, (value, label))| {
                div()
                    .class("number")
                    .attr("data-reveal", "")
                    .style(format!("--d:{}ms", i * 100))
                    .child(
                        div()
                            .class("number__dial")
                            .child(
                                svg()
                                    .class("number__ring")
                                    .attr("viewBox", "0 0 120 120")
                                    .attr("aria-hidden", "true")
                                    .child(
                                        circle()
                                            .attr("cx", "60")
                                            .attr("cy", "60")
                                            .attr("r", "54")
                                            .class("number__track"),
                                    )
                                    .child(
                                        circle()
                                            .attr("cx", "60")
                                            .attr("cy", "60")
                                            .attr("r", "54")
                                            .class("number__arc"),
                                    ),
                            )
                            .child(
                                strong()
                                    .class("number__value")
                                    .attr("data-count", value.to_string())
                                    .text(value.to_string()),
                            ),
                    )
                    .child(span().class("number__label").text(label))
            }),
    )
}

fn architecture(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let node = |item: &Item, class: &str, name: &str| {
        div()
            .class("arch__node")
            .class(class.to_owned())
            .attr("data-reveal", "scale")
            .child(span().class("arch__icon").child(icon(name)))
            .child(
                div()
                    .child(strong().text(item.title))
                    .child(span().text(item.text)),
            )
    };
    let flow = || {
        div()
            .class("arch__flow")
            .attr("aria-hidden", "true")
            .child(span())
            .child(span())
            .child(span())
    };
    let modules = ["radar", "hammer", "link", "plug"];
    section()
        .class("section arch-section")
        .id("architecture")
        .child(head("04", t.arch_label, t.arch_title, t.arch_lead))
        .child(
            div()
                .class("arch")
                .child(node(&t.arch_app, "arch__node--app", "doc"))
                .child(flow())
                .child(
                    div()
                        .class("arch__engine")
                        .attr("data-reveal", "scale")
                        .child(div().class("arch__engine-ring").attr("aria-hidden", "true"))
                        .child(logo())
                        .child(
                            div()
                                .child(strong().text(t.arch_engine.title))
                                .child(span().text(t.arch_engine.text)),
                        ),
                )
                .child(flow())
                .child(
                    div().class("arch__modules").children(
                        t.arch_modules
                            .iter()
                            .zip(modules)
                            .enumerate()
                            .map(|(i, (m, name))| {
                                div()
                                    .class("arch__module")
                                    .attr("data-reveal", "")
                                    .attr("data-tilt", "")
                                    .style(format!("--d:{}ms;--i:{i}", i * 110))
                                    .child(span().class("arch__icon").child(icon(name)))
                                    .child(strong().text(m.title))
                                    .child(span().text(m.text))
                            }),
                    ),
                )
                .child(flow())
                .child(node(&t.arch_ready, "arch__node--ready", "box"))
                .child(flow())
                .child(node(&t.arch_platform, "arch__node--platform", "cloud")),
        )
}

fn heroku(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section()
        .class("section heroku-section")
        .id("heroku")
        .child(head("05", t.heroku_label, t.heroku_title, t.heroku_lead))
        .child(
            div()
                .class("heroku")
                .child(
                    ul().class("checks")
                        .children(t.heroku_points.iter().enumerate().map(|(i, point)| {
                            li().class("check")
                                .attr("data-reveal", "")
                                .style(format!("--d:{}ms", i * 70))
                                .child(
                                    svg()
                                        .class("check__mark")
                                        .attr("viewBox", "0 0 24 24")
                                        .attr("aria-hidden", "true")
                                        .child(
                                            circle()
                                                .attr("cx", "12")
                                                .attr("cy", "12")
                                                .attr("r", "10"),
                                        )
                                        .child(path().attr("d", "m7.5 12.5 3 3 6-6.5")),
                                )
                                .child(span().text(*point))
                        })),
                )
                .child(
                    aside()
                        .class("cnb")
                        .attr("data-reveal", "scale")
                        .attr("data-tilt", "")
                        .child(span().class("cnb__border").attr("aria-hidden", "true"))
                        .child(
                            div()
                                .class("cnb__stack")
                                .attr("aria-hidden", "true")
                                .child(span())
                                .child(span())
                                .child(span()),
                        )
                        .child(h3().child(icon("layers")).text(t.cnb_title))
                        .child(p().text(t.cnb_text)),
                ),
        )
}

fn security(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons = ["file", "cpu", "box", "key", "shield", "alert", "scroll"];
    section()
        .class("section security-section")
        .id("security")
        .child(head(
            "06",
            t.security_label,
            t.security_title,
            t.security_lead,
        ))
        .child(
            div()
                .class("security")
                .child(
                    div()
                        .class("shield")
                        .attr("aria-hidden", "true")
                        .attr("data-reveal", "scale")
                        .child(span().class("shield__pulse"))
                        .child(span().class("shield__pulse shield__pulse--2"))
                        .child(span().class("shield__pulse shield__pulse--3"))
                        .child(
                            svg()
                                .class("shield__svg")
                                .attr("viewBox", "0 0 24 24")
                                .child(path().attr(
                                    "d",
                                    "M12 2.5 4 5.6v6.1c0 5 3.4 8.4 8 9.8 4.6-1.4 8-4.8 8-9.8V5.6z",
                                ))
                                .child(
                                    path()
                                        .class("shield__tick")
                                        .attr("d", "m8.5 12 2.5 2.5 4.5-5"),
                                ),
                        )
                        .child(span().class("shield__scan")),
                )
                .child(
                    ul().class("sec-list").children(
                        t.security_points.iter().zip(icons).enumerate().map(
                            |(i, (point, name))| {
                                li().class("sec")
                                    .attr("data-reveal", "")
                                    .style(format!("--d:{}ms", i * 70))
                                    .child(span().class("sec__icon").child(icon(name)))
                                    .child(
                                        div()
                                            .child(strong().text(point.title))
                                            .child(span().text(point.text)),
                                    )
                            },
                        ),
                    ),
                ),
        )
}

fn dx(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons = ["git", "flame", "rocket"];
    section()
        .class("section dx-section")
        .id("dx")
        .child(head("07", t.dx_label, t.dx_title, t.dx_lead))
        .child(
            div()
                .class("dx")
                .child(
                    ol().class("dx__steps")
                        .children(t.dx_steps.iter().zip(icons).enumerate().map(
                            |(i, (step, name))| {
                                li().class("dx__step")
                                    .attr("data-reveal", "")
                                    .style(format!("--d:{}ms", i * 120))
                                    .child(span().class("dx__icon").child(icon(name)))
                                    .child(
                                        div()
                                            .child(strong().text(step.title))
                                            .child(span().text(step.text)),
                                    )
                            },
                        )),
                )
                .child(island("terminal", ctx.lang.code(), islands::terminal)),
        )
}

/// The tree of the repository: the prefix drawn before each name, the name, and the
/// index of its description in [`Texts::repo_desc`].
const TREE: [(&str, &str, Option<usize>); 17] = [
    ("", "ryforge/", None),
    ("├── ", "src/", Some(0)),
    ("│   ├── ", "detector/", Some(1)),
    ("│   ├── ", "builder/", Some(2)),
    ("│   ├── ", "compiler/", Some(3)),
    ("│   ├── ", "dependencies/", Some(4)),
    ("│   ├── ", "runtime/", Some(5)),
    ("│   ├── ", "cache/", Some(6)),
    ("│   ├── ", "configuration/", Some(7)),
    ("│   └── ", "logging/", Some(8)),
    ("├── ", "tests/", Some(9)),
    ("├── ", "docs/", Some(10)),
    ("├── ", "examples/", Some(11)),
    ("├── ", "scripts/", Some(12)),
    ("├── ", "README.md", Some(13)),
    ("├── ", "LICENSE", None),
    ("└── ", "CHANGELOG.md", Some(14)),
];

fn repository(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section()
        .class("section repo-section")
        .id("repository")
        .child(head("08", t.repo_label, t.repo_title, t.repo_lead))
        .child(
            div()
                .class("window tree-window")
                .attr("data-reveal", "")
                .child(
                    div()
                        .class("window__bar")
                        .child(span().class("window__dot"))
                        .child(span().class("window__dot"))
                        .child(span().class("window__dot"))
                        .child(em().child(icon("folder")).text("ryforge")),
                )
                .child(ul().class("tree").children(TREE.iter().enumerate().map(
                    |(i, (prefix, name, desc))| {
                        let dir = name.ends_with('/');
                        let depth = prefix.chars().count() / 4;
                        let mut row = li()
                            .class(if dir {
                                "tree__row tree__row--dir"
                            } else {
                                "tree__row"
                            })
                            .style(format!("--i:{i};--depth:{depth}"))
                            .child(
                                span()
                                    .class("tree__prefix")
                                    .attr("aria-hidden", "true")
                                    .text(*prefix),
                            )
                            .child(icon(if dir { "folder" } else { "doc" }))
                            .child(span().class("tree__name").text(*name));
                        if let Some(d) = desc {
                            row = row.child(span().class("tree__desc").text(t.repo_desc[*d]));
                        }
                        row
                    },
                ))),
        )
        .child(
            p().class("note")
                .attr("data-reveal", "")
                .child(icon("alert"))
                .text(t.repo_note),
        )
}

fn roadmap(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons = ["terminal", "cloud", "db", "grid", "chart", "planet"];
    section()
        .class("section roadmap-section")
        .id("roadmap")
        .child(head("09", t.roadmap_label, t.roadmap_title, t.roadmap_lead))
        .child(
            ol().class("roadmap")
                .attr("data-progress", "")
                .child(
                    li().class("roadmap__line")
                        .attr("aria-hidden", "true")
                        .child(span()),
                )
                .children(
                    t.extensions
                        .iter()
                        .zip(icons)
                        .enumerate()
                        .map(|(i, (ext, name))| {
                            li().class("ext")
                                .attr("data-reveal", if i % 2 == 0 { "left" } else { "right" })
                                .attr("data-tilt", "")
                                .style(format!("--i:{i}"))
                                .child(span().class("ext__dot").attr("aria-hidden", "true"))
                                .child(
                                    div()
                                        .class("ext__card card")
                                        .child(
                                            span().class("card__light").attr("aria-hidden", "true"),
                                        )
                                        .child(
                                            div()
                                                .class("ext__top")
                                                .child(span().class("ext__icon").child(icon(name)))
                                                .child(
                                                    span().class("ext__tag").text(t.roadmap_tag),
                                                ),
                                        )
                                        .child(h3().text(ext.title))
                                        .child(p().text(ext.text)),
                                )
                        }),
                ),
        )
        .child(
            p().class("note")
                .attr("data-reveal", "")
                .child(icon("alert"))
                .text(t.roadmap_note),
        )
}

fn identity(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let values = [
        "RYFORGE".to_owned(),
        t.id_values[0].to_owned(),
        t.id_values[1].to_owned(),
        t.id_values[2].to_owned(),
        t.id_values[3].to_owned(),
        t.hero_title.join(" "),
    ];
    let mut seq = Seq(3);
    section()
        .class("section id-section")
        .id("identity")
        .child(head("10", t.id_label, t.id_title, t.id_lead))
        .child(
            div()
                .class("identity")
                .child(
                    article()
                        .class("idcard")
                        .attr("data-reveal", "scale")
                        .attr("data-tilt", "")
                        .child(span().class("idcard__holo").attr("aria-hidden", "true"))
                        .child(
                            div().class("idcard__top").child(logo()).child(
                                div()
                                    .child(strong().text("RYFORGE"))
                                    .child(span().text(t.status)),
                            ),
                        )
                        .child(
                            dl().class("idcard__rows").children(
                                t.id_rows.iter().zip(values).enumerate().map(
                                    |(i, (key, value))| {
                                        div()
                                            .class("idcard__row")
                                            .style(format!("--i:{i}"))
                                            .child(dt().text(*key))
                                            .child(dd().text(value))
                                    },
                                ),
                            ),
                        )
                        .child(
                            div()
                                .class("idcard__code")
                                .attr("aria-hidden", "true")
                                .children((0..42).map(|_| {
                                    span().style(format!("--w:{:.0}px", 1.0 + seq.next() * 4.0))
                                })),
                        ),
                )
                .child(
                    div()
                        .class("goal")
                        .attr("data-reveal", "")
                        .child(span().class("goal__icon").child(icon("flame")))
                        .child(h3().text(t.goal_title))
                        .child(p().text(t.goal_text)),
                ),
        )
}

fn cta(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section()
        .class("cta")
        .id("join")
        .child(
            div()
                .class("cta__rings")
                .attr("aria-hidden", "true")
                .child(span())
                .child(span())
                .child(span())
                .child(span()),
        )
        .child(embers(18, 11))
        .child(
            h2().class("cta__title")
                .attr("data-reveal", "")
                .child(split(t.cta_title, 0)),
        )
        .child(
            p().class("cta__text")
                .attr("data-reveal", "")
                .style("--d:120ms")
                .text(t.cta_text),
        )
        .child(
            div()
                .class("cta__actions")
                .attr("data-reveal", "")
                .style("--d:220ms")
                .child(external(button_link(
                    REPO,
                    "btn--primary",
                    t.cta_primary,
                    "github",
                )))
                .child(external(button_link(
                    RYTHME,
                    "btn--ghost",
                    t.cta_secondary,
                    "arrow",
                ))),
        )
}

// ----- Footer ---------------------------------------------------------------------------

/// The footer: the call to action and the deploy command, the brand, four columns of
/// links, the ecosystem, what the site is made of, the PWA, the signature, the giant
/// wordmark and the legal line.
fn site_footer(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    // (text, link, external)
    let explore: Vec<(&str, String, bool)> = SECTIONS
        .iter()
        .zip(t.nav)
        .map(|(id, text)| (text, ctx.home(id), false))
        .collect();
    let ecosystem: Vec<(&str, String, bool)> = vec![
        ("Rythme", RYTHME.to_owned(), true),
        ("Paquets Rythme", RYTHME_PACKAGES.to_owned(), true),
        ("RYFORGE", REPO.to_owned(), true),
        ("Paquets", PAQUETS.to_owned(), true),
    ];
    let resources: Vec<(&str, String, bool)> = [
        "https://devcenter.heroku.com/articles/buildpack-api",
        "https://buildpacks.io/",
        "https://elements.heroku.com/buildpacks/emk/heroku-buildpack-rust",
        "https://devcenter.heroku.com/",
        "https://www.rust-lang.org/",
    ]
    .iter()
    .zip(t.footer_resources)
    .map(|(url, text)| (text, (*url).to_owned(), true))
    .collect();
    let project: Vec<(&str, String, bool)> = [
        REPO.to_owned(),
        format!("{REPO}/issues"),
        format!("{REPO}/commits/master"),
        PAGES_URL.to_owned(),
        PAQUETS.to_owned(),
    ]
    .into_iter()
    .zip(t.footer_project)
    .map(|(url, text)| (text, url, true))
    .collect();
    let columns = [
        (t.footer_cols[0], explore),
        (t.footer_cols[1], ecosystem),
        (t.footer_cols[2], resources),
        (t.footer_cols[3], project),
    ];

    let top_cta = div()
        .class("footer__cta")
        .attr("data-reveal", "")
        .child(
            a().class("footer__cta-link")
                .href(REPO)
                .attr("target", "_blank")
                .attr("rel", "noopener")
                .child(span().text(t.footer_cta))
                .child(icon("arrow")),
        )
        .child(command(ctx, "footer__cmd"));

    let brand_block = div()
        .class("footer__brand")
        .attr("data-reveal", "")
        .child(brand(ctx, "footer__logo brand"))
        .child(p().class("footer__tagline").text(t.footer_tagline))
        .child(
            ul().class("footer__badges")
                .child(
                    li().class("hot")
                        .child(span().class("status__dot").attr("aria-hidden", "true"))
                        .text(t.status),
                )
                .child(li().text("Rust"))
                .child(li().text("Heroku · emk/rust"))
                .child(li().text("PWA")),
        )
        .child(
            div()
                .class("footer__lang")
                .child(span().text(t.footer_lang))
                .child(lang_switch(ctx)),
        );

    let cols = div()
        .class("footer__cols")
        .children(columns.into_iter().enumerate().map(|(c, (title, links))| {
            div()
                .class("footer__col")
                .attr("data-reveal", "")
                .style(format!("--d:{}ms", c * 80))
                .child(h2().text(title))
                .child(
                    ul().children(links.into_iter().map(|(text, href, opens_tab)| {
                        let link = a()
                            .class("footer__link")
                            .href(href)
                            .child(span().text(text))
                            .child(icon("arrow"));
                        li().child(if opens_tab { external(link) } else { link })
                    })),
                )
        }));

    let projects = [
        ("Rythme", RYTHME, "flame"),
        ("Paquets Rythme", RYTHME_PACKAGES, "box"),
        ("RYFORGE", "", "hammer"),
        ("Paquets", PAQUETS, "layers"),
    ];
    let eco = nav()
        .class("footer__eco")
        .attr("aria-label", t.footer_ecosystem)
        .attr("data-reveal", "")
        .child(
            div()
                .class("footer__eco-head")
                .child(h2().text(t.footer_ecosystem))
                .child(p().text(t.footer_ecosystem_text)),
        )
        .child(
            ul().class("footer__eco-grid")
                .children(projects.iter().zip(t.footer_projects).map(
                    |((name, url, name_icon), text)| {
                        let here = url.is_empty();
                        let mut title =
                            span().class("eco__name").child(icon(name_icon)).text(*name);
                        if here {
                            title = title.child(span().class("eco__here").text(t.footer_here));
                        }
                        let card = a()
                            .class(if here { "eco eco--here" } else { "eco" })
                            .href(if here {
                                ctx.home("")
                            } else {
                                (*url).to_owned()
                            })
                            .child(title)
                            .child(span().class("eco__text").text(text))
                            .child(icon("arrow"));
                        li().child(if here {
                            card.attr("aria-current", "page")
                        } else {
                            external(card)
                        })
                    },
                )),
        );

    let built = div()
        .class("footer__built")
        .attr("data-reveal", "")
        .child(
            div()
                .class("built")
                .child(
                    p().class("built__title")
                        .child(icon("cpu"))
                        .text(t.footer_built),
                )
                .child(
                    ul().class("built__list").children(
                        [
                            "Rust",
                            "Paquets",
                            "Active",
                            "WebAssembly",
                            "PWA",
                            "Heroku",
                            "GitHub Pages",
                        ]
                        .iter()
                        .enumerate()
                        .map(|(i, name)| li().style(format!("--i:{i}")).text(*name)),
                    ),
                ),
        )
        .child(
            div()
                .class("pwa")
                .child(span().class("pwa__icon").child(icon("download")))
                .child(
                    div()
                        .child(strong().text(t.footer_pwa_title))
                        .child(span().text(t.footer_pwa_text)),
                ),
        );

    let credits = div()
        .class("footer__credits")
        .attr("data-reveal", "")
        .child(seal(t.footer_by, t.footer_crafted))
        .child(p().class("footer__by").text(t.footer_by))
        .child(
            p().class("footer__name").children(
                AUTHOR
                    .split(' ')
                    .enumerate()
                    .map(|(i, word)| span().style(format!("--i:{i}")).text(word.to_owned())),
            ),
        )
        .child(p().class("footer__crafted").text(t.footer_crafted));

    let totop = svg()
        .class("totop__text")
        .attr("viewBox", "0 0 100 100")
        .attr("aria-hidden", "true")
        .child(
            defs().child(
                path()
                    .id("totop-circle")
                    .attr("d", "M50 50 m-38 0 a38 38 0 1 1 76 0 a38 38 0 1 1 -76 0"),
            ),
        )
        .child(
            text_svg().child(
                el("textPath")
                    .attr("href", "#totop-circle")
                    .attr("textLength", "236")
                    .attr("lengthAdjust", "spacing")
                    .text(t.totop),
            ),
        );

    footer()
        .class("footer")
        .child(div().class("footer__glow").attr("aria-hidden", "true"))
        .child(top_cta)
        .child(div().class("footer__top").child(brand_block).child(cols))
        .child(eco)
        .child(built)
        .child(credits)
        .child(
            div()
                .class("footer__word")
                .attr("aria-hidden", "true")
                .attr("data-reveal", "")
                .children(
                    "RYFORGE"
                        .chars()
                        .enumerate()
                        .map(|(i, c)| span().style(format!("--i:{i}")).text(c.to_string())),
                ),
        )
        .child(
            div()
                .class("footer__bottom")
                .child(p().class("footer__copy").text(t.footer_rights))
                .child(
                    p().class("footer__privacy")
                        .child(icon("lock"))
                        .text(t.footer_privacy),
                )
                .child(
                    p().class("footer__made")
                        .child(span().class("footer__heart").child(icon("flame")))
                        .text(t.footer_made),
                )
                .child(
                    a().class("totop")
                        .href("#main")
                        .attr("aria-label", t.totop_aria)
                        .child(totop)
                        .child(icon("up")),
                ),
        )
}

/// The seal: the signature written around a circle that turns slowly, the initials in
/// the middle. Decorative (the same words are written right below it).
fn seal(by: &str, crafted: &str) -> Element {
    const RADIUS: f64 = 78.0;
    let ring = format!("{by} {AUTHOR}\u{a0}•\u{a0}{crafted}\u{a0}•\u{a0}").to_uppercase();
    let initials: String = AUTHOR
        .split(' ')
        .filter_map(|word| word.chars().next())
        .collect();
    let circumference = 2.0 * std::f64::consts::PI * RADIUS;
    div()
        .class("seal")
        .attr("aria-hidden", "true")
        .child(
            svg()
                .class("seal__ring")
                .attr("viewBox", "0 0 200 200")
                .child(
                    defs().child(
                        path().id("seal-circle").attr(
                            "d",
                            format!(
                                "M100 100m-{RADIUS} 0a{RADIUS} {RADIUS} 0 1 1 {d} 0a{RADIUS} {RADIUS} 0 1 1 -{d} 0",
                                d = 2.0 * RADIUS
                            ),
                        ),
                    ),
                )
                .child(
                    circle()
                        .class("seal__track")
                        .attr("cx", "100")
                        .attr("cy", "100")
                        .attr("r", "96"),
                )
                .child(
                    circle()
                        .class("seal__track")
                        .attr("cx", "100")
                        .attr("cy", "100")
                        .attr("r", "62"),
                )
                .child(
                    text_svg().class("seal__text").child(
                        el("textPath")
                            .attr("href", "#seal-circle")
                            .attr("textLength", format!("{circumference:.1}"))
                            .attr("lengthAdjust", "spacing")
                            .text(ring),
                    ),
                ),
        )
        .child(span().class("seal__mono").text(initials))
}

// ----- Not found, language picker -----------------------------------------------------

pub fn not_found(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main()
        .class("nf")
        .child(embers(24, 5))
        .child(
            div()
                .class("nf__code")
                .attr("aria-hidden", "true")
                .child(span().text("4"))
                .child(span().class("nf__hex").child(logo()))
                .child(span().text("4")),
        )
        .child(h1().class("nf__title").text(t.nf_title))
        .child(p().class("nf__text").text(t.nf_text))
        .child(button_link(
            &ctx.home(""),
            "btn--primary",
            t.nf_back,
            "arrow",
        ));
    layout(ctx, t.nf_title, t.nf_text, content).status(404)
}

/// The root of the static site (and its `404.html`): the visitor's language opens at
/// once (`auto`), or is picked by hand.
pub fn language_picker(site: &Site, origin: &str, auto: bool) -> Page {
    let ctx = Ctx {
        site,
        lang: Lang::En,
        origin: origin.to_owned(),
        found: false,
    };
    let props = if auto { "en:auto" } else { "en" };
    let content = main()
        .class("nf pick")
        .child(embers(24, 8))
        .child(div().class("pick__logo").child(logo()))
        .child(h1().class("nf__title").text("RYFORGE"))
        .child(p().class("nf__text").text("Build. Package. Deploy."))
        .child(island("picker", props, islands::picker));
    let mut page = layout(&ctx, "RYFORGE", EN_DESCRIPTION, content);
    if !auto {
        page = page.status(404);
    }
    page
}

const EN_DESCRIPTION: &str = crate::i18n::EN.meta_description;
