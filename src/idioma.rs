//! En que idioma esta cada frase del guion, sin internet y al momento. Lo usan el escritorio y Android.
//!
//! El alfabeto decide casi todo el ruso, chino, japones y coreano. Entre los que comparten letras deciden las palabras mas comunes.
//! Una frase corta que podria ser de varios (`No.`) se queda con el idioma de lo que la rodea.

/// Los que sabe hablar la voz, con su nombre. El motor los conoce por el codigo (`motor/colab/idiomas.py`).
pub const IDIOMAS: [(&str, &str); 10] = [
    ("es", "español"),
    ("en", "inglés"),
    ("pt", "portugués"),
    ("fr", "francés"),
    ("it", "italiano"),
    ("de", "alemán"),
    ("ru", "ruso"),
    ("zh", "chino"),
    ("ja", "japonés"),
    ("ko", "coreano"),
];
const OTROS: [(&str, &str); 18] = [
    ("nl", "neerlandés"),
    ("pl", "polaco"),
    ("tr", "turco"),
    ("ro", "rumano"),
    ("sv", "sueco"),
    ("da", "danés o noruego"),
    ("cs", "checo"),
    ("hu", "húngaro"),
    ("fi", "finés"),
    ("id", "indonesio"),
    ("vi", "vietnamita"),
    ("uk", "ucraniano"),
    ("ar", "árabe"),
    ("hi", "hindi"),
    ("el", "griego"),
    ("he", "hebreo"),
    ("th", "tailandés"),
    ("ca", "catalán"),
];

/// Las palabras mas comunes de cada idioma, sin las que casi no distinguen.
const PALABRAS: [(&str, &str); 18] = [
    ("es", "el la los las un una unos unas de del al en y o que qué no sí si se su sus con por para como cómo más pero este esta esto ese esa eso yo tú él ella nosotros ellos me te le lo nos mi tu es son era eran fue está están estaba hay había ha he ser tiene tengo tienes muy ya cuando cuándo donde dónde quién porque también todo toda todos nada nadie algo siempre nunca hoy ayer ahora aquí ahí allí hola gracias adiós buenos buenas días noches señor casa hasta desde sin sobre entre voy vamos quiero puedo puede creo bien solo mucho después antes espera todavía hombre mujer tiempo verdad entonces vez dijo si"),
    ("en", "the a an of to and in is it you that he she was were for on are with as i his her they be at this have has had from or by not but what all when we there can your said which their will would could should how if do does did my me him them who been its now no yes just like into over about out up so then than some never always here where why because don didn t ll ve re m doesn isn wasn won let get got go going know think want see tell come back hello hi please thank thanks goodbye good night day everyone nobody something nothing someone very really old house still too only down us our more much any help wait stop look need left found said again man woman time after before through"),
    ("pt", "o a os as um uma de do da dos das em no na nos nas e ou que não sim se seu sua com por para como mais mas este esta isto esse essa isso eu você ele ela nós eles me te lhe meu minha é são era eram foi está estão estava há havia ser tem tenho muito já quando onde quem porque também tudo todos nada ninguém algo sempre nunca hoje ontem agora aqui ali olá obrigado obrigada adeus bom boa dia noite senhor casa até desde sem sobre entre vou vamos quero posso pode acho bem só depois antes ao à pelo pela num numa tinha fazer espera ainda homem mulher tempo velha velho verdade então foram"),
    ("fr", "le la les un une des de du et ou que qui ne pas oui non se son sa ses avec par pour comme plus mais ce cet cette ces je tu il elle nous vous ils elles me te lui leur mon ma mes ton ta est sont était étaient été a ai as avait avoir être suis es dans en sur au aux y très déjà quand où parce aussi tout tous toute rien personne quelque quelqu toujours jamais aujourd hier maintenant ici là bonjour merci revoir bon bonne nuit jour monsieur maison sans entre vais veux peux peut crois bien seulement après avant l d j c n s qu m t fait faire dit chez laissé ça salut attends vite encore homme femme temps vieux vieille beaucoup vraiment alors voilà avez allez"),
    ("it", "il lo la i gli le un uno una di del della dello dei degli delle a al alla ai alle da dal dalla in nel nella e ed o che chi non sì si suo sua con per come più ma questo questa questi quello quella io tu lui lei noi voi loro mi ti ci mio mia è sono era erano stato sta stanno stava c ha ho hai aveva essere molto già quando dove perché anche tutto tutti niente nessuno qualcosa qualcuno sempre mai oggi ieri adesso ora qui lì ciao grazie arrivederci buon buona buongiorno notte giorno signore casa senza tra fra vado aspetta ancora uomo donna tempo davvero allora presto siamo sei voglio posso può credo bene solo dopo prima l d dell all nell sull cosa fatto"),
    ("de", "der die das den dem des ein eine einen einem einer eines und oder dass nicht ja nein sich sein seine ihr ihre mit von vom für wie mehr aber dieser diese dieses ich du er sie es wir mich dich mir dir ihm ihn uns mein meine ist sind war waren gewesen hat habe haben hatte wird werden wurde kann können muss will im in am an auf aus bei zu zum zur nach über unter vor sehr schon wenn wann wo wer weil auch alles alle nichts niemand etwas jemand immer nie heute gestern jetzt hier dort hallo danke tschüss guten gute nacht tag herr haus bis ohne zwischen noch nur dann so was warum doch als warte schnell wieder mann frau zeit alt alte wirklich bitte komm geh weg bist"),
    ("nl", "de het een en van ik je jij hij zij we wij jullie niet dat die dit is was waren zijn haar hem met voor op aan naar uit bij ook maar als wat wie waar waarom hoe nog wel geen heeft hebben had kan kunnen moet wil worden werd deze er om te door over nu altijd nooit iets niets iemand niemand hallo dank goede nacht dag huis zonder tussen heel zeer al toen mijn jouw onze"),
    ("pl", "nie się jest że w z na do to i a o jak ale co tak był była było są ja ty on ona my wy oni mnie mi mój moja jego jej ich ten ta te tego dla od po za przez przed bez kiedy gdzie kto dlaczego bardzo już tylko też wszystko nic nikt coś ktoś zawsze nigdy dziś wczoraj teraz tutaj tam cześć dziękuję dobry dobra noc dzień dom czy może mam masz ma być"),
    ("tr", "bir ve bu da de için ile çok ama ne o ben sen biz siz onlar beni seni bana sana benim senin var yok değil mi mı mu gibi daha en kadar sonra önce şimdi burada orada nerede nasıl neden kim her hiç şey zaman gün gece ev evet hayır merhaba teşekkür iyi güzel oldu olan olarak dedi"),
    ("ro", "și este sunt nu în la cu pe de din un o care ce mai dar eu tu el ea noi voi ei mă te îl îi mi mea meu lui era erau fost am ai are au să că pentru prin fără când unde cine cum foarte acum aici acolo nimic nimeni ceva cineva mereu niciodată azi ieri bună mulțumesc ziua noapte casă casa după înainte toate tot"),
    ("sv", "och att det är en ett som på av för med den till inte jag du han hon vi ni de mig dig min din var har hade kan ska vill från om men eller när var vem varför hur mycket redan bara också allt inget ingen något någon alltid aldrig idag igår nu här där hej tack god natt dag hus utan mellan efter innan sig"),
    ("da", "og at det er en et som på af for med den til ikke jeg du han hun vi de mig dig min din var har havde kan skal vil fra om men eller når hvor hvem hvorfor hvordan meget kun også alt intet ingen noget nogen altid aldrig dag går nu her der hej tak god nat hus uden mellem efter før sig blev være ble fra ikke noe noen"),
    ("cs", "a je se na že v to s z do i o jak ale co tak byl byla bylo jsou já ty on ona my vy oni mě mi můj moje jeho její ten ta pro od po za přes před bez když kde kdo proč velmi už jen také všechno nic nikdo něco někdo vždy nikdy dnes včera teď tady tam ahoj děkuji dobrý noc den dům jsem jsi není"),
    ("hu", "a az és egy nem hogy is van volt vagy de ez azt én te ő mi ti ők nekem neked meg már csak még ha mint ki mit hol mikor miért hogyan nagyon minden semmi senki valami valaki mindig soha ma tegnap most itt ott szia köszönöm jó éjszakát nap ház után előtt"),
    ("fi", "ja on ei että se hän minä sinä me te he oli ovat olen olet mutta tai kun missä kuka miksi miten hyvin jo vain myös kaikki mitään kukaan jotain joku aina koskaan tänään eilen nyt täällä siellä hei kiitos hyvää yötä päivä talo ilman jälkeen ennen minun sinun hänen tämä oma"),
    ("id", "yang dan di ke dari ini itu untuk dengan tidak ada adalah saya aku kamu anda dia kami kita mereka akan sudah telah bisa harus mau pada atau tetapi tapi juga karena kalau jika kapan dimana siapa mengapa bagaimana sangat hanya semua selalu pernah hari kemarin sekarang sini sana halo terima kasih selamat malam pagi rumah orang seorang"),
    ("vi", "và là của không có một những các cho với này đó tôi bạn anh em chị nó chúng ta họ đã đang sẽ được bị trong ngoài trên dưới khi nào ở đâu ai tại sao rất chỉ cũng tất cả luôn hôm nay xin chào cảm ơn đêm ngày nhà"),
    ("ca", "el la els les un una de del dels al i o que què no amb per com més però aquest aquesta això jo tu ell ella nosaltres em et li ho meu meva és són era eren està estan hi ha havia ser té tinc molt ja quan on qui perquè també tot tots res ningú sempre mai avui ahir ara aquí allà hola gràcies adéu bon bona dia nit senyor casa fins des sense sobre entre vull puc pot crec bé només després abans"),
];

/// Se dicen solas, sin nada mas alrededor que ayude.
const SALUDOS: &str = "hola gracias hello thanks thank goodbye merci bonjour danke hallo grazie buongiorno obrigado obrigada olá";
/// Cuanto tiene que ganar otro idioma al de alrededor para cambiar.
const MARGEN: f32 = 1.3;

/// Letras que casi solo usa un idioma, y cuanto pesan.
const LETRAS: [(&str, &str, f32); 17] = [
    ("es", "ñ¿¡", 2.0),
    ("pt", "ãõ", 2.0),
    ("fr", "œêûëï", 1.0),
    ("fr", "çèàùîôâ", 0.4),
    ("it", "ìòàèù", 0.4),
    ("de", "ß", 3.0),
    ("de", "äöü", 0.8),
    ("pl", "łżśźęąńć", 1.5),
    ("tr", "ğış", 1.5),
    ("ro", "șțăţ", 1.5),
    ("sv", "åäö", 0.7),
    ("da", "øæå", 1.2),
    ("cs", "řěůčšž", 1.2),
    ("hu", "őű", 2.0),
    ("vi", "đơưạảấầậắặẹẻẽếềểệỉịọỏốồổộớờởợụủứừửữựỳỵỷỹ", 1.5),
    ("fi", "äö", 0.4),
    ("ca", "·", 1.5),
];

pub fn sabe(id: &str) -> bool {
    IDIOMAS.iter().any(|(c, _)| *c == id)
}
/// «polaco». De un alfabeto que no se reconoce no se sabe el nombre.
pub fn nombre(id: &str) -> &'static str {
    IDIOMAS.iter().chain(&OTROS).find(|(c, _)| *c == id).map_or("un idioma que no reconozco", |(_, n)| n)
}
/// «Español», para los botones y las listas.
pub fn titulo(n: &str) -> String {
    let mut c = n.chars();
    c.next().map_or(String::new(), |x| x.to_uppercase().chain(c).collect())
}
/// «español, francés e inglés»
pub fn juntos(l: &[&str]) -> String {
    match l.split_last() {
        None => String::new(),
        Some((uno, [])) => uno.to_string(),
        Some((ult, antes)) => format!("{} {} {ult}", antes.join(", "), if ult.starts_with('i') { "e" } else { "y" }),
    }
}
/// El codigo que se eligio a mano. `None` es «Automático».
pub fn elegido(id: &str) -> Option<&'static str> {
    IDIOMAS.iter().find(|(c, _)| *c == id).map(|(c, _)| *c)
}

/// Lo que dice el alfabeto. `None` si son letras latinas o no hay letras.
fn alfabeto(t: &str) -> Option<&'static str> {
    const N: usize = 10;
    const CUAL: [&str; N] = ["", "ko", "ja", "zh", "ru", "ar", "hi", "el", "he", "th"];
    let mut n = [0usize; N];
    let (mut otro, mut ucrania) = (0, false);
    for c in t.chars().filter(|c| c.is_alphabetic()) {
        let k = match c as u32 {
            0..=0x24F | 0x1E00..=0x1EFF | 0xFF21..=0xFF5A => 0,
            0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF => 1,
            0x3040..=0x30FF | 0xFF66..=0xFF9F => 2,
            0x3005 | 0x3400..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x3FFFF => 3,
            0x400..=0x52F => 4,
            0x590..=0x5FF => 8,
            0x600..=0x77F | 0x8A0..=0x8FF | 0xFB50..=0xFEFC => 5,
            0x900..=0x97F => 6,
            0x370..=0x3FF | 0x1F00..=0x1FFF => 7,
            0xE00..=0xE7F => 9,
            _ => {
                otro += 1;
                continue;
            }
        };
        ucrania |= "іїєґІЇЄҐ".contains(c);
        n[k] += 1;
    }
    let ja = n[2] > 0 && n[2] * 8 >= n[3]; // el japones mezcla sus letras con las chinas
                                           // una letra china dice tanto como varias latinas
    let peso = [n[0], n[1] * 2, if ja { (n[2] + n[3]) * 3 } else { 0 }, if ja { 0 } else { n[3] * 3 }, n[4], n[5], n[6], n[7], n[8], n[9]];
    let (k, m) = peso.iter().enumerate().max_by_key(|(k, m)| (**m, N - k))?;
    match k {
        _ if otro > *m => Some("?"),
        0 => None,
        4 if ucrania => Some("uk"),
        k => Some(CUAL[k]),
    }
}

/// Cuanto se parece a cada idioma de letras latinas, en el orden de `PALABRAS`.
fn puntos(t: &str) -> [f32; PALABRAS.len()] {
    static LISTAS: std::sync::LazyLock<std::collections::HashMap<&str, Vec<usize>>> = std::sync::LazyLock::new(|| {
        let mut m: std::collections::HashMap<&str, Vec<usize>> = std::collections::HashMap::new();
        for (i, (_, l)) in PALABRAS.iter().enumerate() {
            for p in l.split_whitespace() {
                let v = m.entry(p).or_default();
                if !v.contains(&i) {
                    v.push(i);
                }
            }
        }
        m
    });
    let mut r = [0.0; PALABRAS.len()];
    let t = t.to_lowercase();
    let ps: std::collections::HashSet<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
    for p in ps {
        let en = LISTAS.get(p).map_or(&[][..], |v| v);
        let fuerte = if SALUDOS.split(' ').any(|x| x == p) { 1.6 } else { 1.0 };
        for &i in en {
            r[i] += fuerte / (en.len() as f32).sqrt(); // la que esta en muchos idiomas dice poco
        }
    }
    for (id, letras, peso) in LETRAS {
        let n = t.chars().filter(|c| letras.contains(*c)).count().min(3) as f32;
        if let Some(i) = PALABRAS.iter().position(|(c, _)| *c == id) {
            r[i] += n * peso;
        }
    }
    r
}

/// El idioma de un texto. `base` es el de lo que lo rodea: se queda con el si no esta claro que sea otro.
fn cual(t: &str, base: &'static str) -> &'static str {
    if let Some(a) = alfabeto(t) {
        return if a == "zh" && base == "ja" { "ja" } else { a }; // un titulo en japones puede ir todo en letras chinas
    }
    if !t.chars().any(char::is_alphabetic) {
        return base;
    }
    let p = puntos(t);
    let de = |id: &str| PALABRAS.iter().position(|(c, _)| *c == id).map_or(0.0, |i| p[i]);
    let mejor = PALABRAS.iter().map(|(c, _)| *c).max_by(|a, b| de(a).total_cmp(&de(b))).unwrap_or(base);
    // decir que no se sabe leer algo exige estar mas seguro, y no puede parecerse a uno que si
    let suyo = IDIOMAS.iter().map(|(c, _)| de(c)).fold(0.0, f32::max);
    if !sabe(mejor) && de(mejor) < 3.0_f32.max(suyo * 1.35) {
        let otro = IDIOMAS.iter().map(|(c, _)| *c).max_by(|a, b| de(a).total_cmp(&de(b))).unwrap_or(base);
        return if de(otro) >= de(base) + MARGEN { otro } else { base };
    }
    // si lo que lo rodea no usa estas letras, basta con cualquier pista
    let margen = if PALABRAS.iter().any(|(c, _)| *c == base) { MARGEN } else { 0.0 };
    if de(mejor) >= de(base) + margen {
        mejor
    } else if margen == 0.0 {
        "en"
    } else {
        base
    }
}

fn gana(t: &str, uno: &str, otro: &str) -> bool {
    let p = puntos(t);
    let de = |id: &str| PALABRAS.iter().position(|(c, _)| *c == id).map_or(0.0, |i| p[i]);
    de(uno) > de(otro)
}

/// Donde empieza y acaba cada oracion.
fn oraciones(t: &str) -> Vec<std::ops::Range<usize>> {
    let mut v = vec![];
    let (mut ini, mut acaba) = (0, false);
    let mut antes = ' ';
    for (i, c) in t.char_indices() {
        let sigue = ".!?…。！？\"'»”’)」』）".contains(c);
        // en chino y japones no hay espacio despues del punto
        if acaba && !sigue && (c.is_whitespace() || "。！？」』）".contains(antes)) || c == '\n' {
            v.push(ini..i);
            (ini, acaba) = (i, false);
        }
        if ".!?…。！？".contains(c) {
            acaba = true;
        } else if !sigue {
            acaba = false;
        }
        antes = c;
    }
    v.push(ini..t.len());
    v.retain(|r| !t[r.clone()].trim().is_empty());
    v
}

/// El idioma de todo el guion: en el que mas se habla. No cuenta lo que no se sabe leer.
pub fn principal(t: &str) -> &'static str {
    let mut n = [0; IDIOMAS.len()];
    for r in oraciones(t) {
        let id = cual(&t[r.clone()], "es");
        if let Some(i) = IDIOMAS.iter().position(|(c, _)| *c == id) {
            n[i] += largo(&t[r]);
        }
    }
    let i = (0..n.len()).max_by_key(|i| (n[*i], std::cmp::Reverse(*i))).unwrap_or(0);
    IDIOMAS[i].0
}

/// Divide lo que dice alguien cada vez que cambia de idioma. `base`: el del guion entero.
pub fn separar(t: &str, base: &'static str) -> Vec<(&'static str, String)> {
    let parrafo = cual(t, base);
    let parrafo = if sabe(parrafo) { parrafo } else { base };
    let mut v: Vec<(&'static str, String)> = vec![];
    for r in oraciones(t) {
        let id = cual(&t[r.clone()], v.last().map_or(parrafo, |u| if u.0 == base { base } else { parrafo }));
        let id = if sabe(id) { id } else { parrafo };
        let id = if id == parrafo && id != base && alfabeto(&t[r.clone()]).is_none() && gana(&t[r.clone()], base, id) { base } else { id };
        match v.last_mut() {
            Some(u) if u.0 == id => u.1.push_str(&t[r]),
            _ => v.push((id, t[r].trim_start().into())),
        }
    }
    v.iter_mut().for_each(|x| x.1.truncate(x.1.trim_end().len()));
    v
}

/// Lo que dice alguien, listo para la maquina. `fijo`: el idioma elegido a mano, que vale para todo.
pub fn frases(t: &str, fijo: Option<&'static str>, base: &'static str) -> Vec<(&'static str, String)> {
    match fijo {
        Some(id) => vec![(id, t.into())],
        None => separar(t, base),
    }
}

/// El de una frase que se corrige sola. `antes`: el que tenia.
pub fn sola(t: &str, antes: &str) -> &'static str {
    let antes = elegido(antes).unwrap_or("es");
    elegido(cual(t, antes)).unwrap_or(antes)
}

/// Los idiomas de un guion, del que mas se habla al que menos.
pub fn todos<'a>(textos: impl Iterator<Item = &'a str>, base: &'static str) -> Vec<&'static str> {
    let mut v: Vec<(&'static str, usize)> = vec![];
    for (id, x) in textos.flat_map(|t| separar(t, base)) {
        match v.iter_mut().find(|(c, _)| *c == id) {
            Some(u) => u.1 += largo(&x),
            None => v.push((id, largo(&x))),
        }
    }
    v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    v.into_iter().map(|(c, _)| c).collect()
}

/// Lo que se tarda en decir, contado en letras del español: una china equivale a unas tres.
pub fn largo(t: &str) -> usize {
    let peso = |c: char| match c as u32 {
        0x3400..=0x9FFF => 30,
        0x1100..=0x11FF | 0xAC00..=0xD7AF => 23,
        0x3040..=0x30FF => 17,
        _ => 10,
    };
    t.chars().map(peso).sum::<usize>() / 10
}

/// Lo que la voz no sabe leer: donde empieza y acaba (en bytes) y en que idioma esta.
pub fn extranos(t: &str) -> Vec<(std::ops::Range<usize>, &'static str)> {
    let base = principal(t);
    let mut v: Vec<(std::ops::Range<usize>, &'static str)> = vec![];
    for r in oraciones(t) {
        let id = cual(&t[r.clone()], base);
        if sabe(id) {
            continue;
        }
        let s = &t[r.clone()];
        let ini = r.start + s.len() - s.trim_start().len();
        match v.last_mut() {
            Some((u, x)) if *x == id && t[u.end..ini].trim().is_empty() => u.end = r.end,
            _ => v.push((ini..r.end, id)),
        }
    }
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reconoce_los_diez() {
        for (id, t) in [
            ("es", "La casa llevaba años cerrada, pero esa tarde encontré la puerta abierta."),
            ("es", "Trescientos hombres contra un imperio. Sin refuerzos. Sin salida."),
            ("en", "I came back to the old house last night, and someone had left the lights on."),
            ("en", "Run! They found us!"),
            ("pt", "Voltei para a casa antiga ontem à noite, e alguém tinha deixado a luz acesa."),
            ("pt", "Eu não sei o que aconteceu, mas ele nunca voltou."),
            ("fr", "Je suis revenu dans la vieille maison hier soir, et quelqu'un avait laissé la lumière allumée."),
            ("fr", "Qui est là ?"),
            ("it", "Sono tornato nella vecchia casa ieri sera, e qualcuno aveva lasciato la luce accesa."),
            ("de", "Ich bin gestern Abend in das alte Haus zurückgekehrt, und jemand hatte das Licht angelassen."),
            ("ru", "Вчера вечером я вернулся в старый дом, и кто-то оставил свет включённым."),
            ("zh", "昨晚我回到了那座老房子，有人把灯开着。"),
            ("ja", "昨夜、古い家に戻ると、誰かが明かりをつけたままにしていた。"),
            ("ko", "어젯밤 오래된 집으로 돌아갔는데, 누군가 불을 켜 두었다."),
        ] {
            assert_eq!(principal(t), id, "{t}");
            assert_eq!(separar(t, "es").len(), 1, "{t}: {:?}", separar(t, "es"));
            assert_eq!(separar(t, "es")[0].0, id, "{t}");
            assert!(extranos(t).is_empty(), "{t}");
        }
    }

    #[test]
    fn varios_en_un_guion() {
        let v = separar("Ella me miró y dijo: ya es tarde. I will never forgive you for this! Y cerró la puerta. No. さようなら。", "es");
        let ids: Vec<_> = v.iter().map(|x| x.0).collect();
        assert_eq!(ids, ["es", "en", "es", "ja"], "{v:?}");
        assert_eq!(v[1].1, "I will never forgive you for this!");
        assert_eq!(v[2].1, "Y cerró la puerta. No.");
        // un nombre o una palabra suelta de fuera no cambia el idioma
        for t in [
            "Me compré un iPhone en Amazon.",
            "Michael Jackson cantó Thriller.",
            "El show fue increíble, wow.",
            "No.",
            "¡Carla!",
            "Ja, ja, ja.",
            "Ciao, bella.",
            "¿Ok?",
        ] {
            assert_eq!(separar(t, "es").iter().map(|x| x.0).collect::<Vec<_>>(), ["es"], "{t}");
        }
        assert_eq!(separar("No. Never.", "en").len(), 1);
        let t = "La luz se apagó y Carla abrió la puerta despacio. I will never forgive you! Wczoraj wieczorem wróciłem do domu i ktoś zostawił światło.";
        assert_eq!(principal(t), "es");
    }

    #[test]
    fn avisa_de_lo_que_no_sabe_leer() {
        for (id, t) in [
            ("pl", "Wczoraj wieczorem wróciłem do starego domu i ktoś zostawił włączone światło."),
            ("tr", "Dün gece eski eve döndüm ve birisi ışığı açık bırakmıştı."),
            ("nl", "Ik ben gisteravond naar het oude huis gegaan en iemand had het licht aan gelaten."),
            ("ar", "عدت إلى المنزل القديم الليلة الماضية."),
            ("hi", "मैं कल रात पुराने घर लौटा।"),
            ("el", "Γύρισα στο παλιό σπίτι χθες το βράδυ."),
            ("uk", "Вчора ввечері я повернувся до старого будинку, і хтось залишив світло."),
        ] {
            let g = format!("Era de noche.\nCarla: {t}\nNadie contestó.");
            let v = extranos(&g);
            assert_eq!(v.iter().map(|x| x.1).collect::<Vec<_>>(), [id], "{t}");
            assert!(g[v[0].0.clone()].ends_with(t), "{:?}", &g[v[0].0.clone()]);
        }
        assert_eq!(nombre("pl"), "polaco");
        assert_eq!(juntos(&["español", "ruso", "inglés"]), "español, ruso e inglés");
        assert_eq!(elegido("fr"), Some("fr"));
        assert_eq!(elegido(""), None);
        assert_eq!(sola("Never again.", "es"), "en");
        assert_eq!(sola("No.", "fr"), "fr");
        assert_eq!((largo("Hola, tú"), largo("你好")), (8, 6));
        let t = "Hola, ¿cómo estás? Esto es una prueba. I am very happy to see you here.";
        assert_eq!(todos([t].into_iter(), "es"), ["es", "en"]);
        assert_eq!(frases(t, Some("de"), "es"), [("de", t.to_string())]);
    }

    #[test]
    fn ninguna_muestra_en_espanol_se_confunde() {
        for v in serde_json::from_str::<Vec<serde_json::Value>>(include_str!("../recursos/voces.json")).unwrap() {
            let textos = v["tonos"].as_object().unwrap().values().chain([&v["texto"]]);
            for t in textos.map(|t| t.as_str().unwrap()) {
                assert_eq!(separar(t, "es").iter().map(|x| x.0).collect::<Vec<_>>(), ["es"], "{t}");
                assert!(extranos(t).is_empty(), "{t}");
            }
        }
    }
}
