//! Preview 01: shadcn's create-page dashboard mock-up (`blocks/preview-02`), card for card, from
//! rune-kit components wearing the preset's kit.

use rune::{Color, El, TextStyle, col, el, icon as draw, row, text};
use rune_kit_core::{
    Accordion, AccordionItem, BarChart, Badge, Button, Kit, Progress, SegmentedControl, Select, SelectAppearance, Slider,
    Switch, TextArea,
};
use rune_theme_shadcn::icons::Ic;
use rune_theme_shadcn::{Shadcn, Variant, button_skin};

use crate::app::{Open, State};

pub(crate) const CURRENCIES: [&str; 4] =
    ["USD — United States Dollar", "EUR — Euro", "GBP — British Pound", "JPY — Japanese Yen"];

pub(crate) fn ext(k: &Kit) -> &Shadcn {
    k.ext_override::<Shadcn>().expect("the preview wears a shadcn kit")
}

/// shadcn's `Card`: header (title, description, action), content, optional footer.
pub(crate) fn card(k: &Kit, key: &str, head: Option<(&str, &str)>, action: Option<El>, body: El, footer: Option<El>) -> El {
    let x = ext(k);
    let look = &x.card;
    let pad = look.padding;
    let mut c = col().key(key.to_owned()).w_full().radius(look.radius).fill(look.fill).py(pad).gap(look.gap);
    if head.is_some() || action.is_some() {
        let (title, desc) = head.unwrap_or(("", ""));
        let words = col()
            .grow(1.0)
            .gap(4.0)
            .children((!title.is_empty()).then(|| text(title.to_owned()).font(look.title).color(look.ink).wrap()))
            .children((!desc.is_empty()).then(|| text(desc.to_owned()).font(look.text).color(x.colors.muted_foreground).wrap()));
        c = c.child(row().w_full().px(pad).gap(8.0).items_start().child(words).children(action));
    }
    c = c.child(col().w_full().px(pad).child(body));
    if let Some(f) = footer {
        c = c.child(row().w_full().px(pad).child(f));
    }
    k.elevate(c, &look.shadows)
}

pub(crate) fn muted(k: &Kit, s: impl Into<String>) -> El {
    text(s.into()).font(ext(k).card.text).color(ext(k).colors.muted_foreground).wrap()
}

pub(crate) fn strong(k: &Kit, s: impl Into<String>) -> El {
    let t = ext(k).card.text;
    text(s.into()).font(TextStyle { weight: 500.0, ..t }).color(ext(k).colors.foreground)
}

pub(crate) fn caps(k: &Kit, s: &str) -> El {
    text(s.to_uppercase()).font(k.ty.small_medium.tracking(0.6)).color(ext(k).colors.muted_foreground)
}

pub(crate) fn big(k: &Kit, s: &str, size: f32) -> El {
    let family = ext(k).card.title.family;
    text(s.to_owned()).font(TextStyle::new(size, 600.0).lh(size * 1.2).family(family)).color(ext(k).colors.foreground)
}

pub(crate) fn button(k: &Kit, label: &str, variant: Variant) -> Button {
    Button::new(label.to_owned()).skin(button_skin(k, variant))
}

/// A ghost square holding one of the preset's icons (close buttons, row menus).
pub(crate) fn icon_button(k: &Kit, key: &str, ic: Ic, label: &str) -> El {
    let x = ext(k);
    let m = k.metrics.icon_button.map(|b| b.small);
    let (side, radius) = m.map_or((28.0, 6.0), |m| (m.size, m.radius));
    el().key(key.to_owned())
        .size(side, side)
        .radius(radius)
        .center()
        .role("button")
        .label(label.to_owned())
        .hover(x.colors.muted)
        .child(draw(x.icon(ic), 16.0).color(x.colors.foreground))
}

/// Corners for boxes inside a card: `rounded-lg`, never rounder than the card (square styles stay
/// square).
pub(crate) fn inner_radius(k: &Kit) -> f32 {
    k.radius.lg.min(ext(k).card.radius)
}

/// A tinted tile inside a card (`bg-muted/50 rounded-lg`).
pub(crate) fn tile(k: &Kit, body: El) -> El {
    let x = ext(k);
    body.radius(inner_radius(k)).fill(x.colors.muted.alpha(0.5)).padding(16.0)
}

fn label(k: &Kit, s: &str) -> El {
    strong(k, s)
}

fn currency(s: &State, k: &Kit, key: &'static str, name: &str, layer: &mut Vec<El>) -> El {
    Select::new(key, &CURRENCIES)
        .label(name.to_owned())
        .appearance(SelectAppearance::Field)
        .fill()
        .current(Some(CURRENCIES[s.demo.currency]))
        .open(s.open == Open::Demo(key))
        .on_toggle(move |s: &mut State| s.toggle(Open::Demo(key)))
        .on_close(|s: &mut State| s.close())
        .on_choose(|s: &mut State, v: &str, _| {
            s.demo.currency = CURRENCIES.iter().position(|c| *c == v).unwrap_or(0);
            s.close();
        })
        .build(k, layer)
}

pub(crate) fn page(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let gap = if matches!(ext(k).preset.get(rune_theme_shadcn::Key::Style), "lyra" | "mira") { 24.0 } else { 40.0 };
    let column = |w: f32, cards: Vec<El>| col().w(w).gap(gap).children(cards);
    row()
        .key("preview-01")
        .padding(gap)
        .gap(gap)
        .items_start()
        .child(column(380.0, vec![contribution_history(s, k), distribute_track(k), dividend_income(k), syncing(k)]))
        .child(column(380.0, vec![payout_threshold(s, k, layer), claimable_balance(k), preferences(s, k, layer), kitchen_island(s, k)]))
        .child(column(
            760.0,
            vec![
                savings_targets(k),
                recent_transactions(k),
                row().w_full().gap(gap).items_start().child(col().grow(1.0).child(sidebar_nav(k))).child(col().grow(1.0).child(faq(s, k))),
            ],
        ))
}

fn contribution_history(_: &State, k: &Kit) -> El {
    let x = ext(k);
    let chart = BarChart::new("contributions")
        .bars([("Dec", 800.0), ("Jan", 1100.0), ("Feb", 900.0), ("Mar", 1300.0), ("Apr", 750.0), ("May", 1400.0)])
        .height(180.0)
        .color(x.colors.chart[1])
        .build(k);
    let stat = |label: &str, value: &str, note: &str| {
        tile(k, col().grow(1.0).gap(4.0).child(caps(k, label)).child(big(k, value, 18.0)).child(muted(k, note)))
    };
    let body = col()
        .w_full()
        .gap(16.0)
        .child(chart)
        .child(row().w_full().gap(12.0).child(stat("Upcoming", "May 25, 2024", "$1,000 scheduled")).child(stat("Auto-save plan", "Accelerated", "Recurring weekly")));
    let footer = button(k, "View Full Report", Variant::Default).build(k).w_full();
    card(k, "contribution-history", Some(("Contribution History", "Last 6 months of activity")), None, body, Some(footer))
}

fn empty(k: &Kit, key: &str, ic: Ic, title: &str, desc: &str, action: El) -> El {
    let x = ext(k);
    let media = el()
        .size(40.0, 40.0)
        .radius(inner_radius(k))
        .center()
        .fill(x.colors.muted)
        .child(draw(x.icon(ic), 18.0).color(x.colors.foreground));
    let body = col()
        .w_full()
        .py(16.0)
        .gap(8.0)
        .center()
        .child(media)
        .child(text(title.to_owned()).font(x.card.title).color(x.colors.foreground))
        .child(muted(k, desc).align(rune::Align::Center))
        .child(el().h(8.0))
        .child(action);
    card(k, key, None, None, body, None)
}

fn distribute_track(k: &Kit) -> El {
    let action = button(k, "Create Release", Variant::Default).build(k);
    empty(k, "distribute-track", Ic::Plus, "Distribute Track", "Upload your first master to start reaching listeners on Spotify, Apple Music, and more.", action)
}

fn syncing(k: &Kit) -> El {
    let action = button(k, "Cancel", Variant::Outline).build(k);
    empty(k, "syncing", Ic::Loader2, "Syncing your accounts", "We're pulling in your latest transactions. This usually takes a few seconds.", action)
}

fn dividend_income(k: &Kit) -> El {
    let rows = [
        ("Vanguard VIG", "450 Shares", "$1,842.10"),
        ("S&P 500 VOO", "112 Shares", "$928.40"),
        ("Apple AAPL", "85 Shares", "$340.00"),
        ("Realty Income", "320 Shares", "$1,139.50"),
    ];
    let body = col().w_full().gap(8.0).children(rows.map(|(name, shares, amount)| {
        tile(k, row().w_full().center_y().child(col().grow(1.0).child(strong(k, name)).child(muted(k, shares))).child(strong(k, amount)))
    }));
    let close = icon_button(k, "dividend-close", Ic::X, "Close");
    card(k, "dividend-income", Some(("Q2 Dividend Income", "Quarterly dividend payouts across your portfolio holdings.")), Some(close), body, None)
}

fn payout_threshold(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let amount = format!("${:.2}", s.demo.payout);
    let slider = Slider::new("payout", s.demo.payout)
        .range(50.0..=10000.0)
        .step(50.0)
        .label("Minimum Payout Amount")
        .hide_label()
        .fill()
        .on_change(|s: &mut State, v, _| s.demo.payout = v)
        .build(k);
    let notes = TextArea::new(&s.demo.notes)
        .width(None)
        .placeholder("Add any notes for this payout configuration...")
        .on_edit(|s: &mut State| &mut s.demo.notes)
        .build(k)
        .key("notes");
    let body = col()
        .w_full()
        .gap(16.0)
        .child(col().w_full().gap(8.0).child(label(k, "Preferred Currency")).child(currency(s, k, "currency", "Preferred Currency", layer)))
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(row().w_full().center_y().child(label(k, "Minimum Payout Amount").grow(1.0)).child(big(k, &amount, 24.0)))
                .child(slider)
                .child(row().w_full().justify_between().child(muted(k, "$50 (MIN)")).child(muted(k, "$10,000 (MAX)"))),
        )
        .child(col().w_full().gap(8.0).child(label(k, "Notes")).child(notes));
    let footer = button(k, "Save Threshold", Variant::Default).build(k).w_full();
    let close = icon_button(k, "payout-close", Ic::X, "Close");
    card(
        k,
        "payout-threshold",
        Some(("Payout Threshold", "Set the minimum balance required before a payout is triggered.")),
        Some(close),
        body,
        Some(footer),
    )
}

fn claimable_balance(k: &Kit) -> El {
    let x = ext(k);
    let dot = el().size(6.0, 6.0).radius(3.0).fill(rune::oklch(0.795, 0.184, 86.047));
    let line = |l: &str, v: &str| row().w_full().justify_between().child(muted(k, l)).child(strong(k, v));
    let sums = tile(
        k,
        col()
            .w_full()
            .gap(10.0)
            .child(line("Net Royalties", "$0.00"))
            .child(line("Processing Fee", "-$0.00"))
            .child(el().h(1.0).w_full().fill(x.colors.border))
            .child(line("Total Ready to Claim", "$0.00 USD")),
    );
    let body = col()
        .w_full()
        .gap(16.0)
        .child(col().gap(6.0).items_start().child(big(k, "$0.00", 36.0)).child(Badge::new("Pending Setup").leading(dot).build(k)))
        .child(sums)
        .child(muted(k, "Once your bank is connected, balances over $10.00 are automatically eligible for monthly distribution on the 15th of each month."));
    card(k, "claimable-balance", Some(("", "Claimable Balance")), None, body, None)
}

fn setting(k: &Kit, key: &'static str, title: &str, desc: &str, on: bool, flip: fn(&mut State)) -> El {
    row()
        .w_full()
        .gap(12.0)
        .items_start()
        .child(col().grow(1.0).gap(2.0).child(strong(k, title)).child(muted(k, desc)))
        .child(Switch::new(on).key(key).label(title.to_owned()).hide_label().on_toggle(flip).build(k))
}

fn preferences(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let x = ext(k);
    let body = col()
        .w_full()
        .gap(16.0)
        .child(col().w_full().gap(8.0).child(label(k, "Default Currency")).child(currency(s, k, "currency-2", "Default Currency", layer)))
        .child(setting(k, "public-stats", "Public Statistics", "Allow others to see your total stream count and listening activity", s.demo.public_stats, |s| s.demo.public_stats = !s.demo.public_stats))
        .child(el().h(1.0).w_full().fill(x.colors.border))
        .child(setting(k, "email", "Email Notifications", "Monthly royalty reports and distribution updates", s.demo.email, |s| s.demo.email = !s.demo.email));
    let footer = row()
        .w_full()
        .justify_between()
        .child(button(k, "Reset", Variant::Outline).build(k))
        .child(button(k, "Save Preferences", Variant::Default).build(k));
    let close = icon_button(k, "preferences-close", Ic::X, "Close");
    card(k, "preferences", Some(("Preferences", "Manage your account settings and notifications.")), Some(close), body, Some(footer))
}

fn kitchen_island(s: &State, k: &Kit) -> El {
    let x = ext(k);
    let scenes = SegmentedControl::new(&["Cooking", "Dining", "Nightlight", "Focus"], Some(s.demo.scene))
        .key("scenes")
        .on_pick(|s: &mut State, i, _| {
            s.demo.scene = i;
            s.demo.lights = [[90.0, 70.0, 30.0, 0.0], [50.0, 40.0, 20.0, 60.0], [15.0, 20.0, 0.0, 80.0], [100.0, 85.0, 0.0, 0.0]][i];
        })
        .build(k);
    let lights = [(Ic::Sun, "Brightness"), (Ic::Thermometer, "Color Temp"), (Ic::Volume2, "Volume"), (Ic::Timer, "Fade")];
    let rows = lights.into_iter().enumerate().map(|(i, (ic, name))| {
        let slider = Slider::new(format!("light-{i}"), s.demo.lights[i])
            .range(0.0..=100.0)
            .label(name.to_owned())
            .hide_label()
            .width(110.0)
            .on_change(move |s: &mut State, v, _| s.demo.lights[i] = v)
            .build(k);
        row()
            .w_full()
            .h(40.0)
            .px(12.0)
            .gap(10.0)
            .center_y()
            .radius(inner_radius(k))
            .border(1.0, x.colors.border)
            .child(draw(x.icon(ic), 16.0).color(x.colors.foreground))
            .child(strong(k, name).grow(1.0))
            .child(slider)
    });
    let body = col().w_full().gap(10.0).child(scenes).children(rows.collect::<Vec<_>>());
    let toggle = Switch::new(s.demo.island).key("island").label("Kitchen Island").hide_label().on_toggle(|s: &mut State| s.demo.island = !s.demo.island).build(k);
    card(k, "kitchen-island", Some(("Kitchen Island", "Hue Color Ambient")), Some(toggle), body, None)
}

fn savings_targets(k: &Kit) -> El {
    let goal = |label: &str, amount: &str, pct: f32, saved: &str| {
        tile(
            k,
            col()
                .grow(1.0)
                .gap(10.0)
                .child(caps(k, label))
                .child(big(k, amount, 30.0))
                .child(Progress::new(Some(pct)).build(k))
                .child(row().w_full().justify_between().child(muted(k, format!("{}% achieved", (pct * 100.0).round()))).child(strong(k, saved))),
        )
    };
    let body = col()
        .w_full()
        .gap(16.0)
        .child(row().w_full().gap(12.0).child(goal("Retirement", "$420,000", 0.65, "$273,000")).child(goal("Real Estate", "$85,000", 0.32, "$27,200")))
        .child(muted(k, "You have not met your targets for this year."));
    let action = button(k, "New Goal", Variant::Outline).control_size(rune_kit_core::ControlSize::Small).build(k);
    card(k, "savings-targets", Some(("Savings Targets", "Active milestones for 2024")), Some(action), body, None)
}

fn recent_transactions(k: &Kit) -> El {
    let x = ext(k);
    let rows = [
        (Ic::Coffee, "Blue Bottle Coffee", "Food & Drink", "Today, 10:24 AM", "-$6.50"),
        (Ic::ShoppingCart, "Whole Foods Market", "Groceries", "Yesterday", "-$142.30"),
        (Ic::Wallet, "Stripe Payout", "Income", "Oct 12", "+$4,200.00"),
        (Ic::Car, "Uber Technologies", "Transport", "Oct 11", "-$24.10"),
        (Ic::Tv, "Netflix Subscription", "Entertainment", "Oct 10", "-$19.99"),
    ];
    let n = rows.len();
    let body = col().w_full().children(rows.into_iter().enumerate().map(|(i, (ic, name, kind, when, amount))| {
        let media = el()
            .size(36.0, 36.0)
            .radius(inner_radius(k))
            .center()
            .fill(x.colors.muted)
            .child(draw(x.icon(ic), 16.0).color(x.colors.foreground));
        let line = row()
            .w_full()
            .py(10.0)
            .gap(12.0)
            .center_y()
            .child(media)
            .child(col().grow(1.0).child(strong(k, name)).child(muted(k, kind)))
            .child(muted(k, when).w(140.0))
            .child(strong(k, amount).w(96.0).align(rune::Align::End))
            .child(icon_button(k, &format!("tx-more-{i}"), Ic::MoreHorizontal, "More"));
        if i + 1 < n { line.border_sides([0.0, 0.0, 1.0, 0.0], x.colors.border) } else { line }
    }));
    card(k, "recent-transactions", Some(("Recent Transactions", "Your latest account activity.")), None, body, None)
}

fn sidebar_nav(k: &Kit) -> El {
    let x = ext(k);
    let c = &x.colors;
    let group = |title: &str, items: &[(Ic, &str)], active: usize| {
        col()
            .w_full()
            .gap(2.0)
            .child(text(title.to_owned()).font(k.ty.small_medium).color(c.sidebar_foreground.alpha(0.7)).px(8.0).py(4.0))
            .children(items.iter().enumerate().map(|(i, (ic, name))| {
                let on = i == active;
                row()
                    .w_full()
                    .h(32.0)
                    .px(8.0)
                    .gap(8.0)
                    .center_y()
                    .radius(inner_radius(k))
                    .fill(if on { c.sidebar_accent } else { Color::TRANSPARENT })
                    .hover(c.sidebar_accent)
                    .child(draw(x.icon(*ic), 16.0).color(c.sidebar_foreground))
                    .child(text((*name).to_owned()).font(TextStyle { weight: if on { 500.0 } else { 400.0 }, ..x.card.text }).color(if on { c.sidebar_accent_foreground } else { c.sidebar_foreground }))
            }).collect::<Vec<_>>())
    };
    let nav = col()
        .w_full()
        .padding(8.0)
        .gap(12.0)
        .child(group("Overview", &[(Ic::LayoutDashboard, "Dashboard"), (Ic::ArrowLeftRight, "Transactions"), (Ic::TrendingUp, "Investments"), (Ic::Building2, "Accounts"), (Ic::PieChart, "Spending")], 0))
        .child(group("Account", &[(Ic::User, "Profile"), (Ic::CreditCard, "Billing"), (Ic::Bell, "Notifications"), (Ic::Shield, "Security"), (Ic::Paintbrush, "Appearance")], 1));
    k.elevate(
        nav.key("sidebar-nav").radius(x.card.radius).fill(c.sidebar).border(1.0, c.sidebar_border),
        &k.elevation.raised[..k.elevation.raised.len().saturating_sub(1)],
    )
}

const FAQ: [(&str, &str); 3] = [
    ("How secure is my financial data with Ledger?", "We use bank-level AES-256 encryption, SOC 2 Type II certified infrastructure, and never store your credentials. All connections use read-only access tokens."),
    ("How do I connect my bank or investment accounts?", "Go to Settings > Linked Accounts and search for your institution. We support over 12,000 banks and brokerages via Plaid and MX."),
    ("Can I export my data for tax purposes?", "Yes. Navigate to Reports > Tax Export to download a CSV or PDF summary of your transactions, dividends, and capital gains for any tax year."),
];

fn faq(s: &State, k: &Kit) -> El {
    let tabs = SegmentedControl::new(&["General", "Billing", "Goals"], Some(s.demo.faq_tab))
        .key("faq-tabs")
        .on_pick(|s: &mut State, i, _| s.demo.faq_tab = i)
        .build(k);
    let mut acc = Accordion::new();
    for (i, (q, a)) in FAQ.iter().enumerate() {
        acc = acc.item(
            AccordionItem::new(*q)
                .key(format!("faq-{i}"))
                .expanded(s.demo.faq_open == i)
                .wrap()
                .on_toggle(move |s: &mut State| s.demo.faq_open = if s.demo.faq_open == i { usize::MAX } else { i })
                .child(muted(k, *a).pb(12.0)),
        );
    }
    let body = col().w_full().gap(12.0).child(tabs).child(acc.build(k));
    let footer = button(k, "Contact Support", Variant::Outline).build(k).w_full();
    card(k, "faq", None, None, body, Some(footer))
}
