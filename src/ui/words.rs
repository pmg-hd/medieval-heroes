use super::*;
#[derive(Clone, Copy)]
pub(super) struct Lang(pub bool);
static SPANISH: std::sync::LazyLock<std::collections::HashMap<String, String>> =
    std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("../../assets/i18n/es.json"))
            .expect("Invalid Spanish catalog")
    });
impl Lang {
    pub fn t(self, en: &'static str) -> &'static str {
        if self.0 {
            SPANISH.get(en).map(String::as_str).unwrap_or(en)
        } else {
            en
        }
    }
    pub fn class(self, class: Class) -> &'static str {
        match class {
            Class::Warrior => self.t("Warrior"),
            Class::Mage => self.t("Mage"),
            Class::Priest => self.t("Priest"),
        }
    }
    pub fn role(self, class: Class, spec: Spec) -> &'static str {
        match (class, spec) {
            (Class::Warrior, _) => self.t("Front line"),
            (Class::Priest, _) => self.t("Support"),
            (Class::Mage, Spec::Fire) => self.t("Fire"),
            (Class::Mage, Spec::Frost) => self.t("Frost"),
        }
    }
    pub fn map(self, mode: Mode) -> &'static str {
        match mode {
            Mode::Flags => self.t("Crownfall Vale"),
            Mode::Bases => self.t("Amber Gardens"),
        }
    }
    pub fn goal(self, mode: Mode) -> &'static str {
        match mode {
            Mode::Flags => self.t("Bring the red flag home three times."),
            Mode::Bases => self.t("Hold the circles to earn 1,500 points."),
        }
    }
    pub fn names(self, class: Class, spec: Spec) -> [&'static str; 5] {
        match (class, spec) {
            (Class::Warrior, _) => [
                self.t("Slash"),
                self.t("Charge"),
                self.t("Whirl"),
                self.t("Guard"),
                self.t("Pommel"),
            ],
            (Class::Priest, _) => [
                self.t("Smite"),
                self.t("Heal"),
                self.t("Nova"),
                self.t("Ward"),
                self.t("Grace Leap"),
            ],
            (Class::Mage, Spec::Frost) => [
                self.t("Frostbolt"),
                self.t("Ice Lance"),
                self.t("Frost Nova"),
                self.t("Ice Dash"),
                self.t("Cold Snap"),
            ],
            (Class::Mage, Spec::Fire) => [
                self.t("Fireball"),
                self.t("Ignite"),
                self.t("Blast Wave"),
                self.t("Flame Dash"),
                self.t("Ember"),
            ],
        }
    }
    pub fn combo(self, class: Class, spec: Spec) -> &'static str {
        match (class, spec) {
            (Class::Mage, Spec::Frost) => {
                self.t("Slow with 2 or freeze with 4, then strike with 1.")
            }
            (Class::Mage, Spec::Fire) => {
                self.t("Ignite with 2. Use 1 on the move or stop to cast 3.")
            }
            (Class::Warrior, _) => {
                self.t("Select an enemy at 6–16 m. Shift charges, 2 interrupts.")
            }
            (Class::Priest, _) => {
                self.t("Select an ally to heal with 2 or shield with 4. F1 targets you.")
            }
        }
    }
    pub fn tip(self, class: Class, spec: Spec, i: usize) -> &'static str {
        (match (class, spec) {
            (Class::Warrior, _) => [
                self.t("Deal 32 damage to an enemy in melee range."),
                self.t("Rush to an enemy. Deal 24 damage and stun for 0.75 s."),
                self.t("Hit all nearby enemies for 38 damage."),
                self.t("Take 60% less damage for 4 s."),
                self.t("Deal 14 damage. Interrupt a cast to stun for 0.65 s."),
            ],
            (Class::Priest, _) => [
                self.t("Strike one enemy for 21 damage."),
                self.t("Restore 46 health to your selected ally or yourself."),
                self.t("Heal nearby allies for 21 and deal 17 damage to foes."),
                self.t("Your ally or you take 60% less damage for 4 s."),
                self.t("Leap 6 m. Heal yourself and allies within 4 m for 12."),
            ],
            (Class::Mage, Spec::Frost) => [
                self.t("Stand still. Deal 37 damage and slow the target for 3 s."),
                self.t("Deal 19 damage, 31 to slowed foes or 62 to break a freeze."),
                self.t("Deal 16 damage and freeze nearby enemies for 2.6 s."),
                self.t("Dash 8 m. Ice barrier reduces damage by 60% for 3.5 s."),
                self.t("Interrupt a spell and slow the target for 4 s."),
            ],
            (Class::Mage, Spec::Fire) => [
                self.t("Stand still. Deal 43 damage or 55 to a burning target."),
                self.t("Burn an area for 24 damage plus 7 per second for 4 s."),
                self.t("Deal 26 damage and knock nearby enemies back 3.5 m."),
                self.t("Dash 8 m, leave fire and block 60% damage for 2.5 s."),
                self.t("A quick shot for 18 damage, or 31 against burning foes."),
            ],
        })[i]
    }
}

#[test]
fn translations_cover_all_english_keys() {
    let mut keys = std::collections::HashSet::new();
    for source in [
        include_str!("../ui.rs"),
        include_str!("words.rs"),
        include_str!("menu.rs"),
        include_str!("art.rs"),
        include_str!("panels.rs"),
        include_str!("battle.rs"),
        include_str!("flags.rs"),
        include_str!("signals.rs"),
        include_str!("world.rs"),
    ] {
        for call in source.split(concat!(".", "t(")).skip(1) {
            let Some(key) = call
                .trim_start()
                .strip_prefix('"')
                .and_then(|s| s.split('"').next())
            else {
                continue;
            };
            assert!(
                SPANISH.get(key).is_some_and(|s| !s.is_empty()),
                "Missing translation for {key}"
            );
            keys.insert(key);
        }
    }
    assert_eq!(keys.len(), SPANISH.len());
}
