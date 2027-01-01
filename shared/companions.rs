// Each mod with a companion packages this module, so a player can see in the
// game what the other mods here add. No mod depends on its companions.
use mod_api::{
    ClientHost, ConfigFileError, ConfigPath, ModToast, Registrar, RegistrationContext, SettingSpec,
    Text,
};
use std::sync::atomic::{AtomicU16, Ordering};

struct Mod {
    id: &'static str,
    name: &'static str,
    // Every other mod has to be on the server too.
    client_only: bool,
}

const fn client(id: &'static str, name: &'static str) -> Mod {
    Mod {
        id,
        name,
        client_only: true,
    }
}

const fn both(id: &'static str, name: &'static str) -> Mod {
    Mod {
        id,
        name,
        client_only: false,
    }
}

// The pop-up names companions in this order.
const MODS: [Mod; 14] = [
    client("betterperspective", "Better Perspective"),
    both("weatherfront", "Weatherfront"),
    both("angler", "Angler"),
    both("wardrobe", "Wardrobe"),
    client("skyreach", "Skyreach"),
    both("hydroflow", "Hydroflow"),
    both("foodandfestivities", "Food & Festivities"),
    both("friendsandfoes", "Friends & Foes"),
    both("deepwild", "Deepwild"),
    both("furnitureanddecor", "Furniture & Decor"),
    both("snowbound", "Snowbound"),
    both("toysandgadgets", "Toys & Gadgets"),
    both("trailbound", "Trailbound"),
    both("voxtrail", "Voxtrail"),
];
const KNOCKS: Mod = both("heknockstwice", "He Knocks Twice");

struct Link {
    owner: &'static str,
    other: &'static str,
    en: &'static str,
    pl: &'static str,
}

const fn link(
    owner: &'static str,
    other: &'static str,
    en: &'static str,
    pl: &'static str,
) -> Link {
    Link {
        owner,
        other,
        en,
        pl,
    }
}

const LINKS: &[Link] = &[
    link(
        "angler",
        "betterperspective",
        "Shows your hands and bites as you eat a catch.",
        "Pokazuje dłonie i kolejne kęsy, gdy jesz złowioną rybę.",
    ),
    link(
        "angler",
        "foodandfestivities",
        "Lets you cook some catches on the stove.",
        "Pozwala przyrządzić część ryb w piecu i na kuchence.",
    ),
    link(
        "angler",
        "friendsandfoes",
        "Adds penguins and seals that eat your raw catches.",
        "Dodaje pingwiny i foki, które jedzą Twoje surowe ryby.",
    ),
    link(
        "angler",
        "wardrobe",
        "Adds a fishing outfit. Its float leaves the belt while you hold a rod.",
        "Dodaje strój rybaka. Spławik znika z pasa, gdy trzymasz wędkę.",
    ),
    link(
        "betterperspective",
        "foodandfestivities",
        "Adds holiday meals with their own hand animations.",
        "Dodaje świąteczne potrawy z własnymi animacjami dłoni.",
    ),
    link(
        "betterperspective",
        "angler",
        "Adds 29 edible catches with their own hand animations.",
        "Dodaje 29 jadalnych ryb z własnymi animacjami dłoni.",
    ),
    link(
        "betterperspective",
        "friendsandfoes",
        "Adds animals you reach out to when you feed them.",
        "Dodaje zwierzęta, do których wyciągasz dłoń przy karmieniu.",
    ),
    link(
        "betterperspective",
        "snowbound",
        "Adds huskies and reindeer you reach out to when you feed or harness them.",
        "Dodaje husky i renifery, do których wyciągasz dłoń przy karmieniu i zaprzęganiu.",
    ),
    link(
        "betterperspective",
        "toysandgadgets",
        "Adds gadgets you hold in animated hands.",
        "Dodaje gadżety, które trzymasz w animowanych dłoniach.",
    ),
    link(
        "furnitureanddecor",
        "friendsandfoes",
        "Some presents may surprise you.",
        "Niektóre prezenty mogą Cię zaskoczyć.",
    ),
    link(
        "furnitureanddecor",
        "deepwild",
        "Adds the Brood Mother, whose head you can hang on a wall.",
        "Dodaje Matkę robali, której głowę powiesisz na ścianie.",
    ),
    link(
        "foodandfestivities",
        "betterperspective",
        "Animates your hands as you eat and drink holiday meals.",
        "Animuje dłonie, gdy jesz i pijesz świąteczne potrawy.",
    ),
    link(
        "foodandfestivities",
        "angler",
        "Adds more fish for baked fish, fish platters and chowder.",
        "Dodaje więcej ryb do pieczenia, na półmisek i do zupy rybnej.",
    ),
    link(
        "friendsandfoes",
        "betterperspective",
        "Animates your hands as you feed animals and use equipment.",
        "Animuje dłonie, gdy karmisz zwierzęta i używasz wyposażenia.",
    ),
    link(
        "friendsandfoes",
        "angler",
        "Adds more raw fish you can feed to penguins and seals.",
        "Dodaje więcej surowych ryb, którymi nakarmisz pingwiny i foki.",
    ),
    link(
        "friendsandfoes",
        "furnitureanddecor",
        "Adds presents. Some may surprise you.",
        "Dodaje prezenty. Niektóre mogą Cię zaskoczyć.",
    ),
    link(
        "heknockstwice",
        "voxtrail",
        "Lets the Postman mimic your voice. Turn it on in Voxtrail’s settings.",
        "Pozwala Listonoszowi naśladować Twój głos. Włącz to w ustawieniach Voxtrail.",
    ),
    link(
        "skyreach",
        "weatherfront",
        "Adds moving weather fronts, ground snow and local fog.",
        "Dodaje wędrujące fronty pogodowe, śnieg na ziemi i lokalną mgłę.",
    ),
    link(
        "skyreach",
        "hydroflow",
        "Raises storm waves that lift boats.",
        "Wznosi sztormowe fale, które unoszą łodzie.",
    ),
    link(
        "hydroflow",
        "skyreach",
        "Draws the waves of the sea.",
        "Rysuje fale na morzu.",
    ),
    link(
        "snowbound",
        "betterperspective",
        "Animates your hands as you feed, harness and saddle animals.",
        "Animuje dłonie, gdy karmisz, zaprzęgasz i siodłasz zwierzęta.",
    ),
    link(
        "toysandgadgets",
        "betterperspective",
        "Shows your hands on every gadget and moves your arms in third person.",
        "Pokazuje dłonie na gadżetach i porusza rękami w trzeciej osobie.",
    ),
    link(
        "toysandgadgets",
        "trailbound",
        "Swap your glider for a backpack without unloading it.",
        "Zamieniaj lotnię z plecakiem bez wypakowywania rzeczy.",
    ),
    link(
        "toysandgadgets",
        "wardrobe",
        "Wear a back accessory when you take off your glider.",
        "Po zdjęciu lotni możesz założyć ozdobę na plecy.",
    ),
    link(
        "wardrobe",
        "toysandgadgets",
        "Adds a glider you can wear in the back slot.",
        "Dodaje lotnię, którą możesz założyć w slocie na plecach.",
    ),
    link(
        "voxtrail",
        "heknockstwice",
        "Adds the Postman, who can mimic your voice.",
        "Dodaje Listonosza, który potrafi naśladować Twój głos.",
    ),
    link(
        "wardrobe",
        "weatherfront",
        "Makes clothes protect you from cold, rain and snow.",
        "Sprawia, że ubrania chronią przed zimnem, deszczem i śniegiem.",
    ),
    link(
        "wardrobe",
        "trailbound",
        "Share the back slot between a backpack and an accessory.",
        "Pozwala nosić plecak zamiast ozdoby na plecach.",
    ),
    link(
        "wardrobe",
        "angler",
        "Adds eleven rods that take the float off the fishing belt.",
        "Dodaje jedenaście wędek, które zdejmują spławik z pasa rybaka.",
    ),
    link(
        "weatherfront",
        "wardrobe",
        "Adds clothes that keep you warm and dry.",
        "Dodaje ubrania, które chronią przed zimnem i wilgocią.",
    ),
    link(
        "weatherfront",
        "skyreach",
        "Draws the simulated clouds and rain in the sky.",
        "Rysuje na niebie symulowane chmury i opady.",
    ),
    link(
        "angler",
        "deepwild",
        "Adds acid lakes to fish in and plants that attract certain fish.",
        "Dodaje łowiska w kwasie i rośliny, którymi zwabisz wybrane ryby.",
    ),
    link(
        "angler",
        "snowbound",
        "Adds huskies that eat your raw catches.",
        "Dodaje husky, które jedzą Twoje surowe ryby.",
    ),
    link(
        "betterperspective",
        "trailbound",
        "Adds chalk and crystals with their own hand animations.",
        "Dodaje kredę i kryształy z własnymi animacjami dłoni.",
    ),
    link(
        "deepwild",
        "foodandfestivities",
        "Turns cave plants into meals with special effects.",
        "Zamienia jaskiniowe rośliny w potrawy ze specjalnymi efektami.",
    ),
    link(
        "deepwild",
        "angler",
        "Lets you fish in acid and attract certain fish with cave plants.",
        "Pozwala łowić w kwasie i wabić wybrane ryby jaskiniowymi roślinami.",
    ),
    link(
        "deepwild",
        "friendsandfoes",
        "Brings calm Springbacks to the Hot Springs.",
        "Sprowadza spokojne Źródlarki do gorących źródeł.",
    ),
    link(
        "deepwild",
        "skyreach",
        "Shades cave ice, crystals and turquoise water.",
        "Cieniuje jaskiniowy lód, kryształy i turkusową wodę.",
    ),
    link(
        "deepwild",
        "weatherfront",
        "Adds cold that hot baths and Embercups protect you from.",
        "Dodaje chłód, przed którym chronią gorące kąpiele i Żarokielichy.",
    ),
    link(
        "deepwild",
        "wardrobe",
        "Adds a Toadstool Hat that Caplings follow and a sloth outfit that Crystal Sloths wave at.",
        "Dodaje kapelusz z muchomora, za którym chodzą Kapeluszki, i strój leniwca, do którego machają kryształowe leniwce.",
    ),
    link(
        "deepwild",
        "furnitureanddecor",
        "Lets you hang the head of the Brood Mother on a wall.",
        "Pozwala powiesić na ścianie głowę Matki robali.",
    ),
    link(
        "foodandfestivities",
        "deepwild",
        "Adds cave plants for more recipes with special effects.",
        "Dodaje jaskiniowe rośliny do kolejnych potraw ze specjalnymi efektami.",
    ),
    link(
        "foodandfestivities",
        "weatherfront",
        "Lets hot meals and lit fireplaces warm you up.",
        "Sprawia, że ciepłe potrawy i rozpalone kominki Cię ogrzewają.",
    ),
    link(
        "friendsandfoes",
        "deepwild",
        "Adds Hot Springs where calm Springbacks live.",
        "Dodaje gorące źródła, w których żyją spokojne Źródlarki.",
    ),
    link(
        "friendsandfoes",
        "foodandfestivities",
        "Adds treats for penguins, seals and ptarmigans.",
        "Dodaje przysmaki dla pingwinów, fok i pardw.",
    ),
    link(
        "betterperspective",
        "deepwild",
        "Shows the 3D mushroom caps above your hand.",
        "Pokazuje trójwymiarowe kapelusze grzybów nad dłonią.",
    ),
    link(
        "skyreach",
        "trailbound",
        "Casts softer shadows around placed packs.",
        "Zmiękcza cienie wokół postawionych plecaków.",
    ),
    link(
        "skyreach",
        "deepwild",
        "Adds ice caves and hot springs with their own shading.",
        "Dodaje lodowe jaskinie i gorące źródła z własnym cieniowaniem.",
    ),
    link(
        "snowbound",
        "angler",
        "Adds more raw fish you can feed to huskies.",
        "Dodaje więcej surowych ryb, którymi nakarmisz husky.",
    ),
    link(
        "snowbound",
        "foodandfestivities",
        "Adds husky rations that heal more.",
        "Dodaje racje dla husky, które lepiej leczą.",
    ),
    link(
        "wardrobe",
        "deepwild",
        "Adds Caplings that follow a Toadstool Hat and materials for the sloth, exterminator and larva outfits.",
        "Dodaje Kapeluszki, które chodzą za kapeluszem z muchomora, i składniki strojów leniwca, tępiciela i larwy.",
    ),
    link(
        "weatherfront",
        "deepwild",
        "Adds hot baths and Embercups that keep you warm.",
        "Dodaje gorące kąpiele i Żarokielichy, które Cię ogrzewają.",
    ),
    link(
        "weatherfront",
        "foodandfestivities",
        "Adds hot meals that keep you warm.",
        "Dodaje ciepłe potrawy, które Cię ogrzewają.",
    ),
];

fn all() -> impl Iterator<Item = &'static Mod> {
    MODS.iter().chain([&KNOCKS])
}

fn links(owner: &str) -> impl Iterator<Item = (&'static Link, &'static Mod)> {
    LINKS
        .iter()
        .filter(move |l| l.owner == owner)
        .filter_map(|l| Some((l, all().find(|m| m.id == l.other)?)))
}

fn label(me: &str, key: &str) -> String {
    format!("setting.{me}.works_with.{key}")
}

fn row(me: &str, other: &Mod, installed: bool) -> SettingSpec {
    let state = if installed { "installed" } else { "missing" };
    SettingSpec::choice(
        format!("works_with.{}", other.id),
        label(me, other.id),
        [label(me, state)],
        0,
    )
    .tooltip(label(me, &format!("{}.tip", other.id)))
}

/// Lists the companions on the mod's page. Horizon has no plain text rows,
/// so each one is a choice with a single option.
pub fn register(r: &mut dyn Registrar, cx: &RegistrationContext, me: &str) {
    for (_, other) in links(me) {
        let spec = row(me, other, cx.mods().get(other.id).is_some());
        let key = spec.key.clone();
        if r.register_setting(spec).is_ok() {
            let _ = r.categorize_setting(&key, &label(me, "title"));
        }
    }
}

fn texts(me: &str, polish: bool) -> Vec<(String, String)> {
    let pick = |en: &'static str, pl: &'static str| if polish { pl } else { en };
    let mut out: Vec<_> = [
        ("title", pick("Works with", "Współpracuje z")),
        ("installed", pick("Installed", "Zainstalowany")),
        ("missing", pick("Not installed", "Brak")),
        (
            "toast",
            pick("Your mods can do more", "Twoje mody potrafią więcej"),
        ),
        (
            "toast.text",
            pick(
                "Add %s. See Config in Options → Mods.",
                "Dodaj: %s. Zobacz konfigurację w Opcje → Mody.",
            ),
        ),
    ]
    .map(|(key, text)| (label(me, key), text.to_owned()))
    .into();
    for (link, other) in links(me) {
        let place = if other.client_only {
            pick("Install on your client.", "Zainstaluj u siebie.")
        } else {
            pick(
                "Install on the host and every client.",
                "Zainstaluj u gospodarza i wszystkich graczy.",
            )
        };
        out.push((label(me, other.id), other.name.to_owned()));
        out.push((
            label(me, &format!("{}.tip", other.id)),
            format!("{} {place}", pick(link.en, link.pl)),
        ));
    }
    out
}

/// Belongs to `client_setup`.
pub fn setup(host: &dyn ClientHost, me: &str) {
    for (code, polish) in [("en_us", false), ("pl_pl", true)] {
        let _ = host.set_translations(code, &texts(me, polish));
    }
}

// Joining a server refuses a mod it lacks, so away from your own world only
// client mods are worth naming.
fn missing(loaded: impl Fn(&str) -> bool, own_world: bool) -> Vec<&'static Mod> {
    all()
        .filter(|m| own_world || m.client_only)
        .filter(|m| !loaded(m.id))
        .filter(|m| LINKS.iter().any(|l| l.other == m.id && loaded(l.owner)))
        .collect()
}

// Mods cannot replace each other's toasts. One of them speaks for all.
fn speaker(active: impl Fn(&str) -> bool) -> Option<&'static str> {
    LINKS.iter().map(|l| l.owner).find(|id| active(id))
}

fn names(mods: &[&Mod]) -> String {
    let shown: Vec<_> = mods.iter().take(3).map(|m| m.name).collect();
    let mut text = shown.join(", ");
    if mods.len() > shown.len() {
        text += &format!(" +{}", mods.len() - shown.len());
    }
    text
}

/// Names missing companions once, a few seconds into a world. Every mod
/// remembers them, so removing the one that spoke does not repeat the pop-up.
pub fn tick(host: &dyn ClientHost, me: &str) {
    const WAIT: u16 = 200;
    static TICKS: AtomicU16 = AtomicU16::new(0);
    if host.local_player().is_none() {
        TICKS.store(0, Ordering::Relaxed);
        return;
    }
    let ticks = TICKS.load(Ordering::Relaxed);
    if ticks > WAIT || host.current_screen().is_some() {
        return;
    }
    TICKS.store(ticks + 1, Ordering::Relaxed);
    if ticks < WAIT {
        return;
    }
    let Ok(path) = ConfigPath::new(&format!("{me}/companions.txt")) else {
        return;
    };
    let files = host.config_files();
    let mut seen = match files.read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(ConfigFileError::NotFound) => String::new(),
        Err(e) => {
            eprintln!("{me}: cannot read companions.txt: {e}");
            return;
        }
    };
    let own_world = host
        .client_session()
        .client_server()
        .is_some_and(|s| s.integrated_local);
    let mut new = missing(|id| host.is_loaded(id), own_world);
    new.retain(|m| !seen.lines().any(|id| id == m.id));
    if new.is_empty() {
        return;
    }
    for m in &new {
        seen += m.id;
        seen.push('\n');
    }
    // Without a saved list the pop-up would return in every world.
    if let Err(e) = files.write(&path, seen.as_bytes()) {
        eprintln!("{me}: cannot write companions.txt: {e}");
        return;
    }
    if speaker(|id| host.is_loaded(id) && host.on(id)) != Some(me) {
        return;
    }
    let say = |key| host.translate(&label(me, key)).unwrap_or_default();
    let text = say("toast.text").replace("%s", &names(&new));
    let toast = ModToast::new(Text::literal(say("toast"))).description(Text::literal(text));
    let _ = host.add_toast(toast.display_time(8000).token("companions"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(loaded: &[&str], own_world: bool) -> Vec<&'static str> {
        missing(|id| loaded.contains(&id), own_world)
            .iter()
            .map(|m| m.id)
            .collect()
    }

    #[test]
    fn every_link_names_two_known_mods_once() {
        for (i, l) in LINKS.iter().enumerate() {
            assert!(all().any(|m| m.id == l.owner), "{}", l.owner);
            assert!(all().any(|m| m.id == l.other), "{}", l.other);
            assert!(
                LINKS[..i]
                    .iter()
                    .all(|k| (k.owner, k.other) != (l.owner, l.other))
            );
        }
    }

    #[test]
    fn only_companions_of_installed_mods_are_missing() {
        assert_eq!(
            ids(&["wardrobe", "foodandfestivities"], true),
            [
                "betterperspective",
                "weatherfront",
                "angler",
                "deepwild",
                "toysandgadgets",
                "trailbound"
            ]
        );
        assert!(ids(&["pulse", "sightline", "lifeline"], true).is_empty());
        let every: Vec<_> = all().map(|m| m.id).collect();
        assert!(ids(&every, true).is_empty());
    }

    #[test]
    fn a_remote_server_never_suggests_mods_it_would_refuse() {
        assert_eq!(
            ids(&["wardrobe", "foodandfestivities", "weatherfront"], false),
            ["betterperspective", "skyreach"]
        );
    }

    #[test]
    fn exactly_one_installed_mod_speaks() {
        let on = |id: &str| ["wardrobe", "toysandgadgets"].contains(&id);
        assert_eq!(speaker(on), Some("toysandgadgets"));
        assert_eq!(speaker(|_| false), None);
    }

    #[test]
    fn long_lists_are_shortened() {
        let mods: Vec<_> = all().take(5).collect();
        assert_eq!(names(&mods[..1]), "Better Perspective");
        assert_eq!(names(&mods), "Better Perspective, Weatherfront, Angler +2");
    }

    #[test]
    fn every_row_is_accepted_and_translated() {
        for l in LINKS {
            let known: Vec<_> = texts(l.owner, false).into_iter().map(|t| t.0).collect();
            let other = all().find(|m| m.id == l.other).unwrap();
            for installed in [false, true] {
                let spec = row(l.owner, other, installed);
                assert!(spec.check().is_ok(), "{}", spec.key);
                assert!(known.contains(&spec.label));
                assert!(known.contains(spec.tooltip.as_ref().unwrap()));
            }
        }
    }

    #[test]
    fn both_languages_have_the_same_keys() {
        for m in all() {
            let keys = |pl| texts(m.id, pl).into_iter().map(|t| t.0).collect::<Vec<_>>();
            assert_eq!(keys(false), keys(true));
        }
    }
}
