//! The market's rules and records: listings, licenses, price ranges and the boxes items go back
//! to. No server needed here.
//!
//! A player lists what they hold at a price per unit; others buy the whole listing with money of
//! the Basics plugin. MINEVATES PATCH (issue #16): no tax and no fee: money leaves the economy by
//! licenses, which raise how many listings a player may have up at once for 30 days. Listings
//! are shown by item, cheapest per unit first. A listing that is not sold in time goes to its
//! seller's box. Items are kept as the text of `mcsv_common::items` (every part of the item), so
//! they come back exactly as they went in.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const NS: &str = "market";
/// Longest item text the market keeps; longer items (a full shulker box, say) cannot be sold.
pub const MAX_ITEM: usize = 30_000;
const DAY: u64 = 86_400;

/// Lowest and highest price per unit of one item.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Range {
    pub min: f64,
    pub max: f64,
}

impl Range {
    /// Representable cent prices, with binary floating-point noise removed first.
    pub fn cent_bounds(self) -> Option<(f64, f64)> {
        let clean = |n: f64| (n * 100.0 * 1_000_000.0).round() / 1_000_000.0;
        let lo = clean(self.min).ceil() / 100.0;
        let hi = clean(self.max).floor() / 100.0;
        (lo <= hi).then_some((lo, hi))
    }
}

/// A license on sale: how many listings at once, and what it costs.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tier {
    pub listings: u32,
    pub price: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    /// Listings anybody may have up at once without a license.
    pub free_listings: u32,
    /// The licenses on sale (sold through `/market licenca`, which the `/shop` runs).
    pub licenses: Vec<Tier>,
    pub license_days: u32,
    /// Hours a listing stays up.
    pub listing_hours: f64,
    /// Price per unit for items with no range of their own.
    pub min_price: f64,
    pub max_price: f64,
    /// Suggested unit price for items without a custom range or current offers.
    pub suggested_price: f64,
    /// Ranges per item, by its name without `minecraft:` (`diamond = { min = 5, max = 80 }`).
    pub prices: BTreeMap<String, Range>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            free_listings: 2,
            licenses: vec![Tier { listings: 5, price: 800.0 }, Tier { listings: 10, price: 1800.0 }, Tier { listings: 15, price: 3000.0 }],
            license_days: 30,
            listing_hours: 168.0,
            min_price: 0.1,
            max_price: 100_000.0,
            suggested_price: 10.0,
            prices: BTreeMap::new(),
        }
    }
}

impl Config {
    pub fn cleaned(mut self) -> Config {
        let d = Config::default();
        let fix = |v: f64, lo: f64, hi: f64, def: f64| if v.is_finite() { v.clamp(lo, hi) } else { def };
        self.free_listings = self.free_listings.min(200);
        self.licenses.retain(|t| t.listings > 0 && t.price.is_finite() && t.price >= 0.0);
        self.licenses.iter_mut().for_each(|t| t.listings = t.listings.min(200));
        self.license_days = self.license_days.clamp(1, 365);
        self.listing_hours = fix(self.listing_hours, 0.1, 24.0 * 60.0, d.listing_hours);
        self.min_price = fix(self.min_price, 0.01, 1e12, d.min_price);
        self.max_price = fix(self.max_price, self.min_price, 1e13, d.max_price).max(self.min_price);
        self.suggested_price = if self.suggested_price.is_finite() { self.suggested_price } else { d.suggested_price }.clamp(self.min_price, self.max_price);
        self.prices = std::mem::take(&mut self.prices)
            .into_iter()
            .filter(|(_, r)| r.min.is_finite() && r.max.is_finite() && r.min > 0.0 && r.max >= r.min)
            .map(|(k, r)| (k.trim_start_matches("minecraft:").to_owned(), r))
            .collect();
        self
    }

    /// The price range per unit of an item (its record text or its name).
    pub fn range(&self, item: &str) -> Range {
        self.prices.get(name(item)).copied().unwrap_or(Range { min: self.min_price, max: self.max_price })
    }

    /// Cheapest current offer, then the item's range midpoint, otherwise the general suggestion.
    pub fn suggestion(&self, book: &Book, item: &str) -> f64 {
        book.of_kind(kind(item)).first().map_or_else(
            || self.prices.get(name(item)).map_or(self.suggested_price, |r| (r.min + r.max) / 2.0),
            |l| l.unit(),
        )
    }

    pub fn tier(&self, listings: u32) -> Option<Tier> {
        self.licenses.iter().copied().find(|t| t.listings == listings)
    }
}

/// `diamond` of `diamond`, `minecraft:diamond` or `diamond_sword|<data>` (as `mcsv_common::items::name`).
pub fn name(item: &str) -> &str {
    item.split('|').next().unwrap_or(item).trim_start_matches("minecraft:")
}

/// What the market groups listings by: the item, or for items that differ only by their data (an
/// enchanted book's enchantments, a potion's effect) the item with its data, so a Mending book and an
/// Unbreaking book are separate entries showing their enchantment.
pub fn kind(item: &str) -> &str {
    match name(item) {
        "enchanted_book" | "potion" | "splash_potion" | "lingering_potion" | "tipped_arrow" => item.trim_start_matches("minecraft:"),
        n => n,
    }
}

/// Portuguese names for the configured price ranges; other identifiers remain readable.
pub fn display_name(item: &str) -> String {
    match name(item) {
        "diamond" => "Diamante".into(), "gold_ingot" => "Lingote de ouro".into(),
        "iron_ingot" => "Lingote de ferro".into(), "coal" => "Carvao".into(),
        "lapis_lazuli" => "Lapis-lazuli".into(), "redstone" => "Redstone".into(),
        other => { let text = other.replace('_', " "); let mut chars = text.chars(); match chars.next() { Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()), None => text } }
    }
}

/// `1.234 pilas`, `12,50 pilas`.
pub fn money(n: f64) -> String {
    let n = round2(n);
    let whole = n.abs().trunc() as u64;
    let cents = ((n.abs() - n.abs().trunc()) * 100.0).round() as u64;
    let mut digits = whole.to_string();
    let mut out = String::new();
    while digits.len() > 3 {
        let tail = digits.split_off(digits.len() - 3);
        out = format!(".{tail}{out}");
    }
    let sign = if n < 0.0 { "-" } else { "" };
    if cents == 0 { format!("{sign}{digits}{out} pilas") } else { format!("{sign}{digits}{out},{cents:02} pilas") }
}

pub fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Listing {
    pub id: u64,
    pub seller: String,
    pub seller_name: String,
    pub item: String,
    pub count: u8,
    /// For the whole listing.
    pub price: f64,
    /// Epoch seconds.
    pub listed: u64,
    pub ends: u64,
}

impl Listing {
    pub fn may_buy(&self, buyer: &str) -> bool { self.seller != buyer }

    pub fn quote(&self, expected: &Listing, quantity: u8, now: u64) -> Option<(f64, f64)> {
        if self != expected || self.ends <= now || quantity == 0 || quantity > self.count { return None; }
        if quantity == self.count { return Some((self.price, 0.0)); }
        let price = round2(self.unit() * f64::from(quantity));
        Some((price, round2(self.price - price)))
    }

    pub fn unit(&self) -> f64 {
        self.price / f64::from(self.count.max(1))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Boxed {
    pub item: String,
    pub count: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct License {
    pub listings: u32,
    /// Epoch seconds.
    pub until: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub next_id: u64,
    pub listings: Vec<Listing>,
    /// Items waiting for their owners (unsold, taken back).
    pub boxes: BTreeMap<String, Vec<Boxed>>,
    /// Money Basics did not take yet, by player key and name.
    pub owed: BTreeMap<String, (String, f64)>,
    /// Sold in all.
    pub sales: u64,
    /// By player key.
    pub licenses: BTreeMap<String, License>,
    /// Sale notices for sellers who were offline.
    pub notices: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The range per unit that was broken.
    Price(Range),
    /// How many listings the player may have.
    TooMany(u32),
    NoItem,
    TooBig,
}

/// One item on sale: its name, the cheapest price per unit, and how many listings.
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    pub name: String,
    pub cheapest: f64,
    pub listings: usize,
    pub quantity: u64,
}

/// Can this be listed? `unit` is the price per unit.
pub fn may_list(cfg: &Config, book: &Book, seller: &str, item: Option<&str>, unit: f64, now: u64) -> Result<(), Refusal> {
    let Some(item) = item else { return Err(Refusal::NoItem) };
    if item.ends_with("|!") || item.len() > MAX_ITEM {
        return Err(Refusal::TooBig);
    }
    let range = cfg.range(item);
    if !unit.is_finite() || unit < range.min || unit > range.max {
        return Err(Refusal::Price(range));
    }
    let limit = book.limit(cfg, seller, now);
    if book.listings.iter().filter(|l| l.seller == seller).count() >= limit as usize {
        return Err(Refusal::TooMany(limit));
    }
    Ok(())
}

impl Book {
    pub fn add(&mut self, cfg: &Config, seller: &str, seller_name: &str, item: String, count: u8, unit: f64, now: u64) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        let price = round2(unit * f64::from(count));
        self.listings.push(Listing { id, seller: seller.to_owned(), seller_name: seller_name.to_owned(), item, count, price, listed: now, ends: now + (cfg.listing_hours * 3600.0) as u64 });
        id
    }

    /// Listings whose time is up go to their sellers' boxes. Returns how many.
    pub fn expire(&mut self, now: u64) -> usize {
        let (gone, keep): (Vec<Listing>, Vec<Listing>) = std::mem::take(&mut self.listings).into_iter().partition(|l| l.ends <= now);
        self.listings = keep;
        let n = gone.len();
        for l in gone {
            self.boxes.entry(l.seller).or_default().push(Boxed { item: l.item, count: l.count });
        }
        self.licenses.retain(|_, lic| lic.until > now);
        n
    }

    pub fn take(&mut self, id: u64) -> Option<Listing> {
        let at = self.listings.iter().position(|l| l.id == id)?;
        Some(self.listings.remove(at))
    }

    /// Listings a player may have up at once.
    pub fn limit(&self, cfg: &Config, key: &str, now: u64) -> u32 {
        let licensed = self.licenses.get(key).filter(|l| l.until > now).map_or(0, |l| l.listings);
        cfg.free_listings.saturating_add(licensed)
    }

    /// A license bought: the same one again adds its days to what is left, another one replaces
    /// it from now. `None` = no such license on sale.
    pub fn grant(&mut self, cfg: &Config, key: &str, listings: u32, now: u64) -> Option<License> {
        cfg.tier(listings)?;
        let days = u64::from(cfg.license_days) * DAY;
        let from = match self.licenses.get(key) {
            Some(l) if l.listings == listings && l.until > now => l.until,
            _ => now,
        };
        let lic = License { listings, until: from + days };
        self.licenses.insert(key.to_owned(), lic);
        Some(lic)
    }

    /// The items on sale, by name, each with its cheapest price per unit.
    pub fn kinds(&self) -> Vec<Kind> {
        let mut by: BTreeMap<&str, Kind> = BTreeMap::new();
        for l in &self.listings {
            let n = kind(&l.item);
            let k = by.entry(n).or_insert_with(|| Kind { name: n.to_owned(), cheapest: f64::INFINITY, listings: 0, quantity: 0 });
            k.cheapest = k.cheapest.min(l.unit());
            k.listings += 1;
            k.quantity += u64::from(l.count);
        }
        by.into_values().collect()
    }

    /// The listings of one [`kind`], cheapest per unit first (then the oldest).
    pub fn of_kind(&self, item: &str) -> Vec<&Listing> {
        let mut all: Vec<&Listing> = self.listings.iter().filter(|l| kind(&l.item) == item).collect();
        all.sort_by(|a, b| a.unit().total_cmp(&b.unit()).then(a.listed.cmp(&b.listed)).then(a.id.cmp(&b.id)));
        all
    }

    pub fn owe(&mut self, key: &str, name: &str, amount: f64) {
        let entry = self.owed.entry(key.to_owned()).or_insert_with(|| (name.to_owned(), 0.0));
        entry.1 = round2(entry.1 + amount);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_rules() {
        let mut cfg = Config { free_listings: 2, ..Config::default() };
        cfg.prices.insert("diamond".into(), Range { min: 5.0, max: 80.0 });
        let mut book = Book::default();
        let r = Range { min: 5.0, max: 80.0 };
        assert_eq!(may_list(&cfg, &book, "a", Some("diamond"), 4.99, 0), Err(Refusal::Price(r)));
        assert_eq!(may_list(&cfg, &book, "a", Some("minecraft:diamond"), 81.0, 0), Err(Refusal::Price(r)));
        assert_eq!(may_list(&cfg, &book, "a", Some("diamond"), f64::NAN, 0), Err(Refusal::Price(r)));
        // No range of its own: the general one
        assert_eq!(may_list(&cfg, &book, "a", Some("dirt"), 0.1, 0), Ok(()));
        assert_eq!(may_list(&cfg, &book, "a", None, 10.0, 0), Err(Refusal::NoItem));
        assert_eq!(may_list(&cfg, &book, "a", Some("shulker_box|!"), 10.0, 0), Err(Refusal::TooBig));
        book.add(&cfg, "a", "A", "diamond".into(), 1, 10.0, 0);
        book.add(&cfg, "a", "A", "diamond".into(), 1, 10.0, 0);
        assert_eq!(may_list(&cfg, &book, "a", Some("diamond"), 10.0, 0), Err(Refusal::TooMany(2)));
        assert_eq!(may_list(&cfg, &book, "b", Some("diamond"), 10.0, 0), Ok(()));
        // One sold or taken back: room for another
        book.take(1);
        assert_eq!(may_list(&cfg, &book, "a", Some("diamond"), 10.0, 0), Ok(()));
    }

    #[test]
    fn books_group_by_enchantment() {
        let cfg = Config { free_listings: 9, ..Config::default() };
        let mut book = Book::default();
        book.add(&cfg, "a", "A", "enchanted_book|002d00000003011701".into(), 1, 150.0, 0);
        book.add(&cfg, "a", "A", "enchanted_book|002d00000003011601".into(), 1, 40.0, 0);
        book.add(&cfg, "a", "A", "enchanted_book|002d00000003011701".into(), 1, 120.0, 0);
        book.add(&cfg, "a", "A", "diamond|0000".into(), 1, 10.0, 0);
        let kinds: Vec<_> = book.kinds().into_iter().map(|k| (k.name, k.listings)).collect();
        assert_eq!(kinds, [("diamond".to_owned(), 1), ("enchanted_book|002d00000003011601".to_owned(), 1), ("enchanted_book|002d00000003011701".to_owned(), 2)]);
        assert_eq!(book.of_kind("enchanted_book|002d00000003011701").first().map(|l| l.unit()), Some(120.0));
        assert_eq!(cfg.suggestion(&book, "enchanted_book|002d00000003011601"), 40.0);
    }

    #[test]
    fn licenses_raise_the_limit_for_their_days() {
        let cfg = Config::default();
        let mut book = Book::default();
        assert_eq!(book.limit(&cfg, "a", 0), 2);
        assert_eq!(book.grant(&cfg, "a", 7, 0), None);
        book.grant(&cfg, "b", 5, 100);
        assert_eq!(book.limit(&cfg, "b", 100), 7);
        let lic = book.grant(&cfg, "a", 10, 100).unwrap();
        assert_eq!(lic.until, 100 + 30 * DAY);
        assert_eq!(book.limit(&cfg, "a", 100 + 30 * DAY - 1), 12);
        assert_eq!(book.limit(&cfg, "a", 100 + 30 * DAY), 2);
        // The same again adds 30 days; another one starts over from now
        assert_eq!(book.grant(&cfg, "a", 10, 200).unwrap().until, 100 + 60 * DAY);
        assert_eq!(book.grant(&cfg, "a", 15, 300).unwrap().until, 300 + 30 * DAY);
        assert_eq!(book.limit(&cfg, "a", 300), 17);
        // Once it ran out, buying it again counts from the day of buying
        assert_eq!(book.grant(&cfg, "a", 15, 300 + 40 * DAY).unwrap().until, 300 + 70 * DAY);
        // A limit of 2 with no license, listings up already stay
        book.add(&cfg, "a", "A", "dirt".into(), 1, 1.0, 0);
        book.expire(300 + 71 * DAY);
        assert!(book.licenses.is_empty());
    }

    #[test]
    fn items_cheapest_per_unit_first() {
        let cfg = Config::default();
        let mut book = Book::default();
        book.add(&cfg, "a", "A", "diamond".into(), 1, 20.0, 1);
        book.add(&cfg, "b", "B", "minecraft:diamond".into(), 10, 15.0, 2);
        book.add(&cfg, "c", "C", "dirt".into(), 64, 0.5, 3);
        book.add(&cfg, "c", "C", "diamond|0010abcd".into(), 2, 15.0, 0);
        let kinds = book.kinds();
        assert_eq!(kinds.iter().map(|k| (k.name.as_str(), k.cheapest, k.listings)).collect::<Vec<_>>(), vec![("diamond", 15.0, 3), ("dirt", 0.5, 1)]);
        let order: Vec<u64> = book.of_kind("diamond").iter().map(|l| l.id).collect();
        // 15 per unit twice (the older first), then 20
        assert_eq!(order, vec![4, 2, 1]);
        assert_eq!(book.listings[1].price, 150.0);
        assert_eq!(kinds[0].quantity, 13);
        assert!(!book.listings[0].may_buy("a"));
        assert!(book.listings[0].may_buy("b"));
    }

    #[test]
    fn unsold_items_go_back_to_their_sellers() {
        let cfg = Config { listing_hours: 1.0, ..Config::default() };
        let mut book = Book::default();
        book.add(&cfg, "a", "A", "diamond".into(), 3, 10.0, 100);
        let id = book.add(&cfg, "b", "B", "emerald".into(), 1, 5.0, 200);
        assert_eq!(book.expire(100 + 3599), 0);
        assert_eq!(book.expire(100 + 3600), 1);
        assert_eq!(book.boxes["a"], vec![Boxed { item: "diamond".into(), count: 3 }]);
        assert_eq!(book.take(id).map(|l| l.price), Some(5.0));
        assert!(book.take(id).is_none());
    }

    #[test]
    fn money_in_pilas() {
        assert_eq!(money(1234567.5), "1.234.567,50 pilas");
        assert_eq!(money(12.0), "12 pilas");
        assert_eq!(money(0.1), "0,10 pilas");
        let mut book = Book::default();
        book.owe("k", "Al", 1.25);
        book.owe("k", "Al", 2.0);
        assert_eq!(book.owed["k"], ("Al".to_owned(), 3.25));
    }

    #[test]
    fn partial_quotes_and_stale_records() {
        let cfg = Config::default();
        let mut book = Book::default();
        book.add(&cfg, "a", "A", "diamond".into(), 3, 1.23, 0);
        let old = book.listings[0].clone();
        assert_eq!(old.quote(&old, 1, 1), Some((1.23, 2.46)));
        assert_eq!(old.quote(&old, 3, 1), Some((3.69, 0.0)));
        assert_eq!(old.quote(&old, 0, 1), None);
        let mut changed = old.clone(); changed.count = 2; changed.price = 2.46;
        assert_eq!(changed.quote(&old, 1, 1), None);
        assert_eq!(old.quote(&old, 1, old.ends), None);
        let mut last = old.clone(); last.count = 1; last.price = 1.23;
        assert_eq!(last.quote(&last, 1, 1), Some((1.23, 0.0)));
        let old_book: Book = serde_json::from_str("{}").unwrap();
        assert!(old_book.notices.is_empty());
    }

    #[test]
    fn cent_price_bounds() {
        assert_eq!(Range { min: 0.29, max: 0.29 }.cent_bounds(), Some((0.29, 0.29)));
        assert_eq!(Range { min: 0.07, max: 0.07 }.cent_bounds(), Some((0.07, 0.07)));
        assert_eq!(Range { min: 0.071, max: 0.079 }.cent_bounds(), None);
        assert_eq!(Range { min: 0.071, max: 0.091 }.cent_bounds(), Some((0.08, 0.09)));
    }

    #[test]
    fn suggested_prices_and_limits() {
        let mut cfg = Config::default();
        cfg.prices.insert("diamond".into(), Range { min: 30.0, max: 150.0 });
        let mut book = Book::default();
        assert_eq!(cfg.suggestion(&book, "dirt"), 10.0);
        assert_eq!(cfg.suggestion(&book, "diamond"), 90.0);
        book.add(&cfg, "seller", "Seller", "diamond".into(), 2, 40.0, 0);
        assert_eq!(cfg.suggestion(&book, "diamond"), 40.0);
        let low = Config { min_price: 20.0, suggested_price: 1.0, ..Config::default() }.cleaned();
        assert_eq!(low.suggested_price, 20.0);
        let high = Config { max_price: 5.0, suggested_price: f64::NAN, ..Config::default() }.cleaned();
        assert_eq!(high.suggested_price, 5.0);
        let high = Config { max_price: 5.0, suggested_price: 50.0, ..Config::default() }.cleaned();
        assert_eq!(high.suggested_price, 5.0);
        let unusual = Config { min_price: 1_000_000.0, max_price: f64::NAN, suggested_price: f64::NAN, ..Config::default() }.cleaned();
        assert_eq!((unusual.min_price, unusual.max_price, unusual.suggested_price), (1_000_000.0, 1_000_000.0, 1_000_000.0));
        let older: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(older.suggested_price, 10.0);
    }

    #[test]
    fn config_is_cleaned() {
        let mut cfg = Config::default();
        cfg.prices.insert("minecraft:iron_ingot".into(), Range { min: 1.0, max: 10.0 });
        cfg.prices.insert("gold_ingot".into(), Range { min: 5.0, max: 1.0 });
        cfg.licenses.push(Tier { listings: 0, price: 1.0 });
        let cfg = cfg.cleaned();
        assert_eq!(cfg.range("iron_ingot"), Range { min: 1.0, max: 10.0 });
        assert_eq!(cfg.range("gold_ingot"), Range { min: cfg.min_price, max: cfg.max_price });
        assert_eq!(cfg.licenses.len(), 3);
    }
}
