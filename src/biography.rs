//! Embedded biography of Nasir al-Din al-Tusi.
//!
//! The text is an original synthesis of the sources listed in
//! `docs/history/biography-sources.md`. The long-form version with notes on
//! disputed points is in `docs/history/nasir-al-din-al-tusi.md`.

/// Biography of Nasir al-Din al-Tusi (1201-1274), in English.
///
/// The text is stored in the library and needs no network at run time.
const BIOGRAPHY: &str = "\
Nasir al-Din al-Tusi (Muhammad ibn Muhammad ibn al-Hasan al-Tusi; Persian: \
Khwaja Nasir al-Din Tusi) was a Persian polymath of the thirteenth century. \
He worked in mathematics, astronomy, philosophy, theology, ethics, and \
medicine. He lived through the Mongol conquest of the Islamic world, served \
as an adviser to the Ilkhanid ruler Hulagu Khan, and directed the building of \
the Maragha Observatory, one of the largest scientific institutions of the \
medieval world.

Al-Tusi was born in Tus, a town in Khorasan in north-eastern Iran, in \
February 1201. The conversion of the Islamic date gives 17 or 18 February \
1201, depending on the conversion table used. His family was Twelver Shia, \
and his father died when he was young. His autobiographical text \
\"Contemplation and Action\" (Sayr wa suluk) is the main source for his early \
years. He studied in Tus and in Nishapur, then an important centre of \
learning. His teachers included Farid al-Din Damad and Qutb al-Din al-Misri. \
He studied logic, philosophy, natural science, mathematics, medicine, and \
jurisprudence. Later in life he was a patron of Rumi, and one of Rumi's poems \
opens with al-Tusi's name.

In the 1220s and 1230s, al-Tusi found patrons among local rulers in eastern \
Iran while the Mongol armies advanced through Khorasan. Around 1235 he \
completed \"Akhlaq-i Nasiri\" (The Nasirean Ethics), a major Persian work on \
ethics and political philosophy. Around 1236, he moved to Alamut, the \
mountain fortress of the Nizari Ismailis in the Alborz mountains, and lived \
under Ismaili patronage for about twenty years. At Alamut he wrote on \
Ismaili doctrine, including \"Rawda-yi taslim\" (The Paradise of Submission). \
Historians debate how far these works express his personal beliefs. In 1256, \
Hulagu Khan captured Alamut and ended the Ismaili state. Al-Tusi then entered \
Mongol service. He became an adviser to Hulagu and later held posts \
including court astrologer and minister of religious endowments. Sources \
differ on the details of his role. Some chronicles place him with Hulagu \
during the capture of Baghdad in 1258; historians treat such reports with \
caution.

In 1259, with Hulagu's support, al-Tusi began building an observatory at \
Maragha in north-western Iran. The site was completed in about 1262. The \
complex included observing instruments, a library, and a school, and it drew \
scholars from many regions. Its main project was a new set of astronomical \
tables, the \"Zij-i Ilkhani\" (Ilkhanic Tables), compiled under al-Tusi's \
direction and completed around 1271. Work at Maragha continued for decades \
after his death and influenced later observatories, notably that of Ulugh Beg \
in Samarkand.

Al-Tusi worked on the reform of Ptolemaic astronomy. In Ptolemy's models, \
the equant point makes a planet's motion appear non-uniform from certain \
viewpoints, which troubled astronomers who required uniform circular motion. \
Al-Tusi's solution, now called the Tusi couple, uses a small circle of \
radius r that rolls inside a fixed circle of radius 2r. A point on the small \
circle moves back and forth along a straight line while both circles turn \
uniformly. This construction produces rectilinear motion from uniform \
circular motion. Al-Tusi used it in his lunar and planetary models, which he \
presented most fully in \"al-Tadhkira fi 'ilm al-hay'a\" (Memoir on the \
Science of Astronomy), written in Arabic and first circulated around 1261. An \
earlier version appears in his Persian \"Risala-yi Mu'iniyya\", and modern \
scholarship shows that it differs in details from the later version.

In mathematics, al-Tusi's main contribution is the systematic treatment of \
trigonometry as an independent field. His \"Treatise on the Complete \
Quadrilateral\" (Kitab al-Shakl al-qatta') gives a full exposition of plane \
and spherical trigonometry with proofs, including the relations among the six \
parts of a spherical triangle. Reference works describe it as the first full \
exposition of trigonometry as a discipline separate from astronomy. It \
influenced later work in the Islamic world and in Europe; connections to \
Regiomontanus's \"De triangulis omnimodis\" (1464) are discussed case by \
case. Al-Tusi also wrote on Euclid's \"Elements\" and on the parallel \
postulate. His sophisticated attempt on the postulate is an important \
medieval contribution to the debate on the foundations of geometry. It did \
not create non-Euclidean geometry, and popular claims that it did are \
incorrect.

Al-Tusi was also an influential philosopher and theologian. His commentary \
on Ibn Sina, \"Sharh al-Isharat\", is a major document of later Avicennian \
philosophy. His \"Tajrid al-i'tiqad\" is a respected exposition of Twelver \
Shia theology that attracted many later commentaries. His other works include \
\"Asas al-iqtibas\" on logic and writings on medicine and mysticism. He wrote \
in both Arabic and Persian, and standard bibliographies count more than 150 \
works. Honorific titles recorded for him include Khwaja, \"ustadh al-bashar\" \
(teacher of mankind), and \"al-mu'allim al-thalith\" (the third teacher, \
after Aristotle and al-Farabi).

Al-Tusi died in June 1274 on a journey to Baghdad. Sources give 25 or 26 \
June 1274 and name Kadhimayn, now part of Baghdad, as the place of burial.

The astronomers connected with Maragha and its successors produced a series \
of non-Ptolemaic models. A prominent historical question is whether these \
models influenced Nicolaus Copernicus (1473-1543), who used a device \
geometrically similar to the Tusi couple in \"De revolutionibus\" (1543). \
Historians such as George Saliba and F. Jamil Ragep argue that transmission \
from the Islamic world is likely or possible; Ragep notes that the route is \
not known and suggests that Italy or Byzantium may have played a part. Other \
historians, such as Viktor Blasjo, argue that the evidence for transmission \
is weak and that independent discovery cannot be ruled out. The debate \
remains open. The Tusi couple is documented in al-Tusi's works and in \
Copernicus's work; the path between them is a matter of historical argument.

Al-Tusi's significance rests on several achievements. He helped to turn \
trigonometry into a separate mathematical discipline. He created a \
mathematical device that became a standard tool in later astronomy. He led \
the Maragha Observatory, which linked scholars across regions and \
traditions. He wrote influential works in philosophy, theology, and ethics \
that remained subjects of study for centuries. He is remembered as a leading \
figure of post-classical Islamic science, and the lunar crater Tusi and the \
minor planet 12394 Tusi are named for him. This library takes his name to \
signal a commitment to precision, mathematical rigor, and intellectual \
breadth in software. The main sources for this biography are Encyclopaedia \
Iranica, Encyclopaedia Britannica, the MacTutor History of Mathematics \
Archive, and the Biographical Encyclopedia of Astronomers. The full source \
list and notes on uncertain points are in the project repository.";

/// Returns a biography of Nasir al-Din al-Tusi (1201-1274).
///
/// # Purpose
///
/// `about_tusi` is the first public function of the Tusi library. It
/// explains the scholar in whose honor the project is named.
///
/// # Return value
///
/// A static string slice (`&'static str`) that holds the complete English
/// biography. The text is embedded in the library, so the call needs no
/// network access, no file system access, and no external API. The call
/// does not allocate and always succeeds.
///
/// # Content and scope
///
/// The biography covers the historical context, life, education, patrons,
/// time at Alamut, Mongol service, the Maragha Observatory, the *Zij-i
/// Ilkhani*, the Tusi couple, the trigonometric treatise, work on the
/// parallel postulate, philosophy and theology, death, legacy, and the
/// debate on possible influence on Copernicus.
///
/// # Historical uncertainties
///
/// Sources differ on the birth date (17 or 18 February 1201) and the death
/// date (25 or 26 June 1274). The text gives both values. The text also
/// presents the Copernicus transmission question as an open debate and
/// rejects the claim that al-Tusi created non-Euclidean geometry.
///
/// # Examples
///
/// ```
/// let biography = tusi::about_tusi();
/// assert!(biography.contains("Nasir al-Din al-Tusi"));
/// assert!(biography.contains("Maragha Observatory"));
/// assert!(!biography.is_empty());
/// ```
///
/// # References
///
/// - Encyclopaedia Iranica, "Tusi, Nasir-al-Din i. Biography" and
///   "ii. As Mathematician and Astronomer".
/// - Encyclopaedia Britannica, "Nasir al-Din al-Tusi".
/// - MacTutor History of Mathematics Archive, "Nasir al-Din al-Tusi".
/// - Biographical Encyclopedia of Astronomers, "Tusi" (F. Jamil Ragep).
/// - F. Jamil Ragep, "The Origins of the Tusi-Couple Revisited".
/// - Viktor Blasjo, "A Critique of the Arguments for Maragha Influence on
///   Copernicus", *Journal for the History of Astronomy* 45 (2014).
///
/// Full source list and notes: `docs/history/biography-sources.md` and
/// `docs/history/research-notes.md`.
pub fn about_tusi() -> &'static str {
    BIOGRAPHY
}
