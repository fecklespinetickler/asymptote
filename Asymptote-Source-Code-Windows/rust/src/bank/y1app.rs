//! Statistics and Mechanics Year 1: questions for textbook sections the first bank missed.
use super::*;

/// Multiple choice from fixed text: (question, right answer, wrong answers, mark-scheme reason).
type Fact = (&'static str, &'static str, &'static [&'static str], &'static str);
pub fn facts(r: &mut Rng, pool: &[Fact], n: usize) -> Vec<Part> {
    let k = r.shuffle((0..pool.len()).collect()); k[..n].iter().map(|&i| { let f = pool[i]; let a = mcq(r, f.1, ms_of(f.2)); p_(f.0, a, ms![format!("B1 {}", f.3)]) }).collect()
}
// ================================================================ 1 Data collection
fn smp_pop(r: &mut Rng) -> Q {
    let (who, n, frame, unit) = r.pick(&[("The manager of a gym with 1200 members wants to know how often members use the pool", 1200.0, "The gym's list of members", "One member of the gym"), ("A school with 900 students wants to know how long students spend travelling", 900.0, "The school's register of students", "One student at the school"), ("A factory makes 5000 batteries a day and wants to know how long they last", 5000.0, "A numbered list of the day's batteries", "One battery"), ("A library with 3400 borrowers wants to know what they think of its opening hours", 3400.0, "The library's list of registered borrowers", "One registered borrower")]);
    let k = r.pick(&[40.0, 50.0, 60.0, 80.0]); let bat = n == 5000.0;
    qs(t!("${who}. A sample of ${k} is taken."), vec![
        p_("Which would be a suitable sampling frame?", mcq(r, frame, ms![t!("The ${k} chosen for the sample"), unit, "The results of the survey"]), ms![t!("B1 ${frame}")]),
        p_("What is a sampling unit here?", mcq(r, unit, ms!["The whole population", t!("The sample of ${k}"), "The question being asked"]), ms![t!("B1 ${unit}")]),
        p_("Give one reason for using a sample rather than a census.", written(), ms![if bat { "B1 Testing a battery uses it up, so a census would leave none to sell" } else { "B1 A sample is quicker, cheaper or gives less data to process than asking the whole population" }]),
        p_("Give one disadvantage of using a sample.", written(), ms!["B1 It may not represent the whole population, or natural variation means a different sample could give a different result"])], k < n)
}
fn smp_sys(r: &mut Rng) -> Q {
    let (k, n) = (r.pick(&[8.0, 10.0, 12.0, 15.0, 20.0, 25.0]), r.pick(&[30.0, 40.0, 50.0, 60.0])); let s = r.int(1.0, k); let j = r.int(4.0, 9.0);
    qs(t!("A list of the ${k * n} employees of a company is numbered from 1 to ${k * n}. A systematic sample of size ${n} is taken."), vec![
        p_("Find the interval between the numbers chosen.", num(k), ms![t!(r"B1 $\frac{${k * n}}{${n}}=${k}$")]),
        p_(t!("The first number chosen, at random from 1 to ${k}, is ${s}. Find the ${j}th number chosen."), num(s + (j - 1.0) * k), ms![t!(r"M1 $${s}+${j - 1.0}\times ${k}$"), t!("A1 ${s + (j - 1.0) * k}")]).traps(traps![(s + j * k, "The first number is already one of them: add the interval one time fewer.")]),
        p_("Which is a disadvantage of systematic sampling?", mcq(r, "It can be biased if there is a pattern in the list", ms!["It cannot be used for large populations", "It needs the population to be split into groups", "It takes longer than a simple random sample"]), ms!["B1 A repeating pattern in the list can introduce bias"])], s + (n - 1.0) * k <= k * n)
}
fn smp_non(r: &mut Rng) -> Q {
    let (a, b) = r.pick(&[(60.0, 40.0), (55.0, 45.0), (70.0, 30.0), (65.0, 35.0)]); let n = r.pick(&[20.0, 40.0, 60.0, 80.0]); let place = r.pick(&["supermarket", "cinema", "museum", "railway station"]);
    qs(t!("A researcher wants the views of visitors to a ${place}. It is known that ${a}% of visitors are adults and ${b}% are children. The researcher stands at the entrance and asks visitors as they arrive, until enough adults and enough children have been asked to match these percentages."), vec![
        p_("Name the sampling method.", mcq(r, "Quota sampling", ms!["Stratified sampling", "Opportunity sampling", "Systematic sampling"]), ms!["B1 Quota sampling: groups are filled in proportion, but the people are not chosen at random"]),
        p_(t!("The sample size is ${n}. How many adults should be asked?"), num(n * a / 100.0), ms![t!(r"B1 $${a / 100.0}\times ${n}=${nm(n * a / 100.0)}$")]),
        p_("Why can this not be a simple random sample?", mcq(r, "Not every visitor has an equal chance of being chosen", ms!["The sample is too small", "Children are included", "The percentages do not add up to 100"]), ms!["B1 There is no sampling frame, and visitors are not equally likely to be chosen"])], a + b == 100.0)
}
fn smp_type(r: &mut Rng) -> Q {
    let k = r.shuffle(vec![("the number of goals scored in a match", 1), ("the time taken to run 100 m", 0), ("the colour of a car", 2), ("the mass of a parcel", 0), ("the number of people in a queue", 1), ("the breed of a dog", 2), ("the temperature at noon", 0), ("the number of texts sent in a day", 1), ("a person's favourite subject", 2)]); let n = ["Quantitative and continuous", "Quantitative and discrete", "Qualitative"];
    let mut v: Vec<Part> = k[..3].iter().map(|(s, i)| p_(t!("What type of data is ${s}?"), mc(ms_of(&n), *i as f64), ms![t!("B1 ${n[*i as usize]}")])).collect();
    let (a, w) = (5.0 * r.int(2.0, 12.0), r.pick(&[5.0, 10.0])); v.push(p_(t!(r"Times, $t$ seconds, are grouped in the class $${a}\le t<${a + w}$. Write down the mid-point of this class."), num(a + w / 2.0), ms![t!("B1 ${nm(a + w / 2.0)}")]));
    qs("These questions are about types of data.", v, true)
}
fn lds_calc(r: &mut Rng) -> Q {
    let x: Vec<f64> = (0..r.int(5.0, 7.0) as i32).map(|_| r.int(2.0, 98.0) / 10.0).collect(); let z = r.int(1.0, 2.0); let n = x.len() as f64 + z + 1.0; let s = sum(&x); let m = s / n;
    let mut l: Vec<String> = x.iter().map(|v| nm(*v)).collect(); l.push("tr".into()); for _ in 0..z as i32 { l.push("0".into()); } let l = r.shuffle(l); let st = r.pick(&["Camborne", "Hurn", "Leeming", "Leuchars", "Heathrow"]);
    let mut v = vec![p_("Describe what “tr” means.", mcq(r, "Trace: less than 0.05 mm of rain", ms!["True: the reading has been checked", "Total rainfall was not recorded", "The gauge was being repaired"]), ms!["B1 Trace, meaning less than 0.05 mm"]),
        p_("Treating “tr” as 0, find the mean daily rainfall, to 3 significant figures.", num(m).sf(3.0).unit("mm"), ms![t!(r"M1 $\frac{${nm(s)}}{${n}}$, counting all ${n} days"), t!("A1 $${sf(m, 3.0)}$ mm")]).traps(traps![(s / (n - 1.0), "Every day counts, including the days with no rain.")])];
    v.extend(facts(r, &[("What are the units of daily mean windspeed in the large data set?", "Knots", &["Metres per second", "Miles per hour", "Oktas"], "Knots (the Beaufort scale is also given)"), ("What is the largest possible value of daily mean total cloud cover?", "8 oktas", &["10 oktas", "100 oktas", "5 oktas"], "Cloud cover is recorded in eighths of the sky, so 8"), ("Which of these places is in the Southern Hemisphere?", "Perth", &["Beijing", "Jacksonville", "Leuchars"], "Perth, in Australia, so July is in its winter"), ("What does a daily maximum relative humidity above 95% suggest?", "Mist and fog", &["Strong winds", "No cloud", "High pressure"], "Mist and fog are likely above 95%"), ("Which years does the large data set cover?", "1987 and 2015", &["1987 to 2015", "2005 and 2015", "1990 and 2010"], "1987 and 2015, from May to October"), ("What are the units of daily mean visibility?", "Decametres", &["Kilometres", "Miles", "Hectopascals"], "Decametres (1 Dm is 10 m)")], 1));
    qs(t!(r#"The daily total rainfall, in mm, at ${st} on ${n} days from the Edexcel large data set was: ${l.join(", ")}."#), v, eq(m * n, s))
}
// ================================================================ 2 Measures of location and spread
fn loc_cen(r: &mut Rng) -> Q {
    let f: Vec<f64> = (0..5).map(|_| r.int(2.0, 12.0)).collect(); let n = sum(&f); let m = f.iter().enumerate().map(|(i, v)| i as f64 * v).sum::<f64>() / n; let top = fmax(&f); if f.iter().filter(|v| **v == top).count() > 1 { return Q::retry(); } let mode = f.iter().position(|v| *v == top).unwrap() as f64;
    let all: Vec<f64> = f.iter().enumerate().flat_map(|(i, v)| vec![i as f64; *v as usize]).collect(); let k = all.len(); let med = if k % 2 == 1 { all[k / 2] } else { (all[k / 2 - 1] + all[k / 2]) / 2.0 };
    qs(t!(r#"The table shows the number of pets owned by each of ${n} students.${dia::table(&[dia::row("Pets", &[0.0, 1.0, 2.0, 3.0, 4.0]), dia::row("Students", &f)])}"#), vec![
        p_("Write down the mode.", num(mode), ms![t!("B1 ${mode}")]).traps(traps![(top, "That is the frequency. The mode is the number of pets.")]),
        p_("Find the median.", num(med), ms![t!(r#"M1 Uses ${if k % 2 == 1 { t!("the ${(n + 1.0) / 2.0}th value") } else { t!("half-way between the ${n / 2.0}th and ${n / 2.0 + 1.0}th values") }}"#), t!("A1 ${med}")]),
        p_("Find the mean, to 3 significant figures.", num(m).sf(3.0), ms![t!(r"M1 $\frac{\sum fx}{\sum f}=\frac{${m * n}}{${n}}$").replace(&js(m * n), &js(rnd(m * n))), t!("A1 $${sf(m, 3.0)}$")])], eq(sum(&all) / n, m))
}
/// Interpolate for the value with `k` items below it.
fn interp(f: &[f64], w: f64, k: f64) -> (usize, f64, f64) { let (mut c, mut i) = (0.0, 0); while c + f[i] < k { c += f[i]; i += 1; } (i, c, (i as f64 + (k - c) / f[i]) * w) }
fn loc_pct(r: &mut Rng) -> Q {
    let w = r.pick(&[5.0, 10.0, 20.0]); let f = [r.int(4.0, 12.0), r.int(12.0, 25.0), r.int(15.0, 30.0), r.int(8.0, 20.0), r.int(3.0, 10.0)]; let n = sum(&f); let p = r.pick(&[10.0, 20.0, 80.0, 90.0]);
    let ((i, c, q1), (j, d, x)) = (interp(&f, w, n / 4.0), interp(&f, w, n * p / 100.0)); let cl: Vec<String> = (0..5).map(|i| t!(r"$${i as f64 * w}\le m<${(i as f64 + 1.0) * w}$")).collect();
    let line = |i: usize, c: f64, k: f64| t!(r"M1 $${i as f64 * w}+\frac{${nm(k)}-${c}}{${f[i]}}\times ${w}$");
    qs(t!(r#"The table shows the marks, $m$, of ${n} students in a test.${dia::table(&[dia::row("Mark", &cl), dia::row("Frequency", &f)])}"#), vec![
        p_("Use linear interpolation to estimate the lower quartile, to 3 significant figures.", num(q1).tol(q1 * 0.02).show(sf(q1, 3.0)), ms![line(i, c, n / 4.0), t!("A1 $${sf(q1, 3.0)}$")]),
        p_(t!("Estimate the ${p}th percentile, to 3 significant figures."), num(x).tol(x * 0.02).show(sf(x, 3.0)), ms![line(j, d, n * p / 100.0), t!("A1 $${sf(x, 3.0)}$")]),
        p_(t!("What does the ${p}th percentile tell you?"), mcq(r, t!("${p}% of the marks are below it"), vec![t!("${p}% of the marks are above it"), t!("A mark of ${p} was the most common"), t!("${p} students scored below it")]), ms![t!("B1 ${p}% of the marks lie below this value")])], i as f64 * w < q1 && q1 <= (i as f64 + 1.0) * w && n != 100.0).keep(n != 100.0)
}
fn spr_ipr(r: &mut Rng) -> Q {
    let w = r.pick(&[4.0, 5.0, 10.0]); let f = [r.int(10.0, 18.0), r.int(12.0, 25.0), r.int(15.0, 30.0), r.int(10.0, 20.0), r.int(10.0, 16.0)]; let n = sum(&f); let (a, b, l, u) = (interp(&f, w, n * 0.1), interp(&f, w, n * 0.9), interp(&f, w, n * 0.25), interp(&f, w, n * 0.75)); let d = b.2 - a.2; let cl: Vec<String> = (0..5).map(|i| t!(r"$${i as f64 * w}\le d<${(i as f64 + 1.0) * w}$")).collect();
    qs(t!(r#"The table shows the distances, $d$ km, that ${n} employees travel to work.${dia::table(&[dia::row("Distance", &cl), dia::row("Frequency", &f)])}"#), vec![
        p_("Estimate the 10% to 90% interpercentile range, to 3 significant figures.", num(d).tol(d * 0.02).show(sf(d, 3.0)).unit("km"), ms![t!("M1 Interpolates for the 10th percentile: $${sf(a.2, 3.0)}$"), t!("M1 Interpolates for the 90th percentile: $${sf(b.2, 3.0)}$"), t!("A1 $${sf(d, 3.0)}$ km")]),
        p_("Estimate the interquartile range, to 3 significant figures.", num(u.2 - l.2).tol((u.2 - l.2) * 0.02).show(sf(u.2 - l.2, 3.0)).unit("km"), ms![t!("M1 $Q_1=${sf(l.2, 3.0)}$ and $Q_3=${sf(u.2, 3.0)}$"), t!("A1 $${sf(u.2 - l.2, 3.0)}$ km")]),
        p_("Why might an interpercentile range be used instead of the range?", mcq(r, "It is not affected by extreme values", ms!["It uses every value", "It is always larger than the range", "It can be found without ordering the data"]), ms!["B1 It ignores the extreme values at each end"])], a.2 < l.2 && l.2 < u.2 && u.2 < b.2)
}
fn spr_code(r: &mut Rng) -> Q {
    let [a, b, n] = [r.pick(&[100.0, 250.0, 500.0, 1000.0]), r.pick(&[2.0, 5.0, 10.0, 20.0]), r.int(10.0, 30.0)]; let my = r.int(12.0, 60.0) / 10.0; let sy = r.int(8.0, 40.0) / 10.0; let s = rnd(my * n); let my = s / n; let (mx, sx) = (a + b * my, b * sy);
    qs(t!(r"The masses, $x$ grams, of ${n} packets are coded using $y=\frac{x-${a}}{${b}}$. The coded values have $\sum y=${s}$ and standard deviation ${sy}."), vec![
        p_(r"Find the mean of $x$, to 4 significant figures.", num(mx).tol(mx * 0.0006).show(sf(mx, 4.0)).unit("g"), ms![t!(r"M1 $\bar{y}=\frac{${s}}{${n}}$ and $\bar{x}=${b}\bar{y}+${a}$"), t!("A1 $${sf(mx, 4.0)}$ g")]),
        p_(r"Find the standard deviation of $x$.", num(sx).unit("g"), ms![t!(r"B1 $${b}\times ${sy}=${nm(sx)}$ g")]).traps(traps![(sx + a, "Adding a constant does not change the spread."), (sy / b, "Multiply by the number you divided by when coding.")])], eq((mx - a) / b, my))
}
// ================================================================ 3 Representations of data
fn out_sd(r: &mut Rng) -> Q {
    let [m, s] = [r.int(30.0, 80.0), r.int(20.0, 90.0) / 10.0]; let k = r.pick(&[2.0, 3.0]); let (lo, hi) = (m - k * s, m + k * s); let x = rnd(hi * 10.0) / 10.0 + r.pick(&[-3.1, -1.7, 1.3, 2.9]); let out = x > hi;
    qs(t!("The reaction times of a group of drivers have mean ${m} and standard deviation ${nm(s)}, in hundredths of a second. An outlier is any value more than ${k} standard deviations from the mean."), vec![
        p_("Find the smallest and largest values that are not outliers. Enter (smallest, largest).", pt(vals![round(lo, 4.0), round(hi, 4.0)]), ms![t!(r"M1 $${m}\pm ${k}\times ${nm(s)}$"), t!("A1 $${nm(lo)}$ and $${nm(hi)}$")]),
        p_(t!("One driver's value was ${nm(x)}. Is it an outlier?"), mcq(r, if out { "Yes" } else { "No" }, ms![if out { "No" } else { "Yes" }]), ms![t!(r#"B1 $${nm(x)}${if out { ">" } else { "<" }}${nm(hi)}$, so it is ${if out { "" } else { "not " }}an outlier"#)]),
        p_("When should an outlier be removed from a set of data?", mcq(r, "When it is clearly an error", ms!["Always", "Whenever it is above the mean", "When the sample is small"]), ms!["B1 Only when it is clearly an error (“cleaning the data”): genuine extreme values should be kept"])], (x - hi).abs() > 0.5)
}
fn rep_box(r: &mut Rng) -> Q {
    let a = 2.0 * r.int(2.0, 6.0); let q: [f64; 5] = { let mut v = [a; 5]; for i in 1..5 { v[i] = v[i - 1] + 2.0 * r.int(if i == 2 || i == 3 { 1.0 } else { 2.0 }, 4.0); } v }; let iq = q[3] - q[1]; let up = q[3] + 1.5 * iq; let low = q[1] - 1.5 * iq; if q[4] > up || q[0] < low { return Q::retry(); } let o = up.ceil() + r.int(1.0, 5.0); let hi = (o / 10.0).ceil() * 10.0;
    qs(t!(r#"The box plot shows the waiting times, in minutes, of patients at a surgery. The cross is an outlier.${dia::boxes(0.0, hi, if hi > 60.0 { 10.0 } else { 5.0 }, &[("", q, vec![o])], "Time (minutes)")} The lower quartile is ${q[1]}, the median is ${q[2]}, the upper quartile is ${q[3]}, and the outlier is ${o}."#), vec![
        p_("Find the interquartile range.", num(iq).unit("minutes"), ms![t!("B1 $${q[3]}-${q[1]}=${iq}$")]),
        p_("What percentage of patients waited longer than the upper quartile?", num(25.0).unit("%"), ms!["B1 25%"]),
        p_(r"Outliers are values more than $1.5\times$ IQR above the upper quartile or below the lower quartile. Find the upper boundary, and so confirm the outlier.", num(up), ms![t!(r"M1 $${q[3]}+1.5\times ${iq}$"), t!("A1 ${nm(up)}, and $${o}>${nm(up)}$")]),
        p_("What does the position of the median in the box suggest?", mcq(r, if q[2] - q[1] == q[3] - q[2] { "The middle half of the data is symmetrical" } else if q[2] - q[1] < q[3] - q[2] { "The times just above the median are more spread out than those just below" } else { "The times just below the median are more spread out than those just above" }, ms!["Half the patients waited for the same time", "There are more values above the median than below"]), ms!["B1 Compares the distances from the median to each quartile"])], o > up && q[2] > q[1] && q[3] > q[2])
}
fn rep_cum(r: &mut Rng) -> Q {
    let f = [2.0 * r.int(2.0, 5.0), 2.0 * r.int(5.0, 10.0), 2.0 * r.int(8.0, 14.0), 2.0 * r.int(4.0, 9.0), 2.0 * r.int(1.0, 4.0)]; let n = sum(&f); let w = 10.0; let mut c = vec![0.0]; for v in &f { c.push(c[c.len() - 1] + v); }
    let pts: Vec<[f64; 2]> = c.iter().enumerate().map(|(i, v)| [i as f64 * w, *v]).collect(); let top = (n / 10.0).ceil() * 10.0; let (m, l, u) = (interp(&f, w, n / 2.0).2, interp(&f, w, n / 4.0).2, interp(&f, w, n * 0.75).2); let k = r.int(3.0, 4.0);
    qs(t!(r#"The cumulative frequency diagram shows the lengths, in minutes, of ${n} phone calls. The points plotted are ${pts.iter().map(|p| t!(r"$(${p[0]},\,${p[1]})$")).collect::<Vec<_>>().join(", ")}, joined by straight lines.${dia::cumulative((0.0, 50.0, 10.0), (0.0, top, if top > 60.0 { 20.0 } else { 10.0 }), &pts, "Length (minutes)")}"#), vec![
        p_("Estimate the median length.", num(m).tol(0.8).show(sf(m, 3.0)).unit("minutes"), ms![t!("M1 Reads across from a cumulative frequency of ${n / 2.0}"), t!("A1 About $${sf(m, 3.0)}$ minutes")]),
        p_("Estimate the interquartile range.", num(u - l).tol(1.5).show(sf(u - l, 3.0)).unit("minutes"), ms![t!("M1 Reads across from ${nm(n / 4.0)} and ${nm(n * 0.75)}"), t!("A1 About $${sf(u, 3.0)}-${sf(l, 3.0)}=${sf(u - l, 3.0)}$ minutes")]),
        p_(t!("Find the number of calls that lasted longer than ${k * 10.0} minutes."), num(n - c[k as usize]), ms![t!("M1 Reads the value ${c[k as usize]} at ${k * 10.0} minutes"), t!("A1 $${n}-${c[k as usize]}=${n - c[k as usize]}$")]).traps(traps![(c[k as usize], "That is the number of shorter calls: subtract from the total.")])], c[5] == n && l < m && m < u)
}
fn rep_hist(r: &mut Rng) -> Q {
    let w = [5.0, 5.0, 10.0, 10.0]; let d = r.until(|r| [r.int(1.0, 5.0), r.int(3.0, 8.0), r.int(2.0, 7.0), r.int(1.0, 4.0)], |d| d[1] != d[2] && d[2] != d[3] && d[0] != d[1]); let e = [0.0, 5.0, 10.0, 20.0, 30.0]; let f: Vec<f64> = (0..4).map(|i| w[i] * d[i]).collect(); let n = sum(&f); let x = f[2] / 2.0 + f[3];
    let bars: Vec<(f64, f64, f64)> = (0..4).map(|i| (e[i], e[i + 1], d[i])).collect();
    qs(t!(r#"The histogram shows the masses, in kg, of suitcases checked in for a flight.${dia::histogram((0.0, 30.0, 5.0), (0.0, 8.0, 1.0), &bars, "Mass (kg)")}"#), vec![
        p_("Find the number of suitcases with a mass between 10 kg and 20 kg.", num(f[2]), ms![t!(r"M1 Frequency is the area of the bar: $10\times ${d[2]}$"), t!("A1 ${f[2]}")]).traps(traps![(d[2], "The height is the frequency density: multiply by the class width.")]),
        p_("Find the total number of suitcases.", num(n), ms![t!(r#"M1 Adds the areas: $${f.iter().map(|v| js(*v)).collect::<Vec<_>>().join("+")}$"#), t!("A1 ${n}")]),
        p_("Estimate the number of suitcases with a mass greater than 15 kg.", num(x), ms![t!(r"M1 $5\times ${d[2]}+10\times ${d[3]}$"), t!("A1 ${x}")]),
        p_("Why is the last answer only an estimate?", mcq(r, "The masses may not be evenly spread within the 10 kg to 20 kg class", ms!["The histogram does not show every suitcase", "The class widths are different", "Frequency density has been rounded"]), ms!["B1 It assumes the values are evenly spread within the class"])], eq(sum(&f), n))
}
fn rep_cmp(r: &mut Rng) -> Q {
    let ([m1, q1], [m2, q2]) = r.until(|r| ([r.int(20.0, 40.0), r.int(5.0, 15.0)], [r.int(20.0, 40.0), r.int(5.0, 15.0)]), |(a, b)| (a[0] - b[0]).abs() > 2.0 && (a[1] - b[1]).abs() > 1.0); let (a, b, what, hi, spread) = r.pick(&[("Route A", "Route B", "journey times, in minutes,", "longer", "journey times"), ("School A", "School B", "marks in a test", "higher", "marks"), ("Variety A", "Variety B", "heights, in cm, of plants", "greater", "heights")]);
    let s = |x: bool, y: bool| t!(r#"${if x { a } else { b }} is ${hi} on average; ${if y { a } else { b }} is more variable"#); let (x, y) = (m1 > m2, q1 > q2); let lo = [m1 - rnd(q1 * 0.45), m2 - rnd(q2 * 0.45)]; let up = [lo[0] + q1, lo[1] + q2];
    qs(t!(r#"The box plots show the ${what} for ${a} and ${b}.${dia::boxes(0.0, 70.0, 10.0, &[("A", [lo[0] - 6.0, lo[0], m1, up[0], up[0] + 7.0], vec![]), ("B", [lo[1] - 5.0, lo[1], m2, up[1], up[1] + 8.0], vec![])], "")} The medians are ${m1} and ${m2}; the interquartile ranges are ${q1} and ${q2}."#), vec![
        p_("Which comparison is correct?", mcq(r, s(x, y), vec![s(x, !y), s(!x, y), s(!x, !y)]), ms![t!(r#"M1 Compares medians: ${m1} and ${m2}, so ${if x { a } else { b }} is ${hi} on average"#), t!(r#"A1 Compares interquartile ranges: ${q1} and ${q2}, so the ${spread} for ${if y { a } else { b }} vary more"#)]),
        p_("Why are the median and interquartile range a sensible pair to use if there are outliers?", mcq(r, "Neither is affected much by extreme values", ms!["They use every data value", "They are always whole numbers", "They are larger than the mean and standard deviation"]), ms!["B1 Extreme values have little effect on either"])], true)
}
// ================================================================ 4 Correlation
fn cor_scat(r: &mut Rng) -> Q {
    let k = r.below(3); let mut g = r.clone(); let pts: Vec<[f64; 2]> = (0..14).map(|i| { let x = 1.0 + i as f64 * 1.25 + g.next(); let n = (g.next() - 0.5) * 5.0; [x, match k { 0 => 3.0 + x * 0.75 + n * 0.7, 1 => 17.0 - x * 0.75 + n * 0.7, _ => 2.0 + g.next() * 15.0 }.clamp(0.6, 19.0)] }).collect(); r.next();
    let (xl, yl, ctx) = [("Hours of revision", "Mark", "hours of revision and marks in a quiz"), ("Age of car (years)", "Value (£1000)", "the ages and values of second-hand cars"), ("Shoe size", "Number of siblings", "shoe sizes and numbers of siblings")][k]; let n = ["Positive correlation", "Negative correlation", "No correlation"];
    let mx = sum(&pts.iter().map(|p| p[0]).collect::<Vec<_>>()) / 14.0; let my = sum(&pts.iter().map(|p| p[1]).collect::<Vec<_>>()) / 14.0; let c: f64 = pts.iter().map(|p| (p[0] - mx) * (p[1] - my)).sum(); let sx: f64 = pts.iter().map(|p| pw(p[0] - mx, 2.0)).sum(); let sy: f64 = pts.iter().map(|p| pw(p[1] - my, 2.0)).sum(); let rr = c / (sx * sy).sqrt(); let ok = match k { 0 => rr > 0.7, 1 => rr < -0.7, _ => rr.abs() < 0.2 };
    qs(t!("The scatter diagram shows data on ${ctx}.${dia::scatter((0.0, 20.0, 5.0), (0.0, 20.0, 5.0), &pts, xl, yl)}"), vec![
        p_("What type of correlation does the diagram show?", mc(ms_of(&n), k as f64), ms![t!("B1 ${n[k]}")]),
        p_("Which is the best interpretation?", mcq(r, ["Students who revised for longer tended to score higher marks", "Older cars tended to have lower values", "There is no sign of a link between the two variables"][k], ms_of(&[["Every student who revised for longer scored a higher mark", "Revising for longer tended to lower the mark"], ["Every older car was worth less than every newer car", "Older cars tended to have higher values"], ["People with larger feet tended to have more siblings", "Shoe size causes the number of siblings to fall"]][k])), ms!["B1 Describes the general trend in context, without claiming it always holds"]),
        p_("Two variables are strongly correlated. What can you conclude about cause?", mcq(r, "Nothing definite: correlation does not imply causation", ms!["One must cause the other", "Neither causes the other", "They must both be caused by a third variable"]), ms!["B1 Correlation alone does not show a causal relationship"])], ok).keep(ok)
}
fn cor_line(r: &mut Rng) -> Q {
    let (xn, yn, xd, a, b, lo, hi) = r.pick(&[("age, $x$ years", "height, $y$ cm", "year of age", 78.0, 6.2, 3.0, 14.0), ("temperature, $x$ °C", "number of ice creams sold, $y$", "1 °C rise", 12.0, 8.5, 12.0, 30.0), ("engine size, $x$ litres", "carbon dioxide emissions, $y$ g/km", "extra litre", 64.0, 38.5, 1.0, 4.0), ("mass of fertiliser, $x$ kg", "crop, $y$ kg", "extra kilogram", 140.0, 12.4, 2.0, 20.0)]);
    let x = r.int(lo + 1.0, hi - 1.0); let far = r.bool(); let z = if far { hi * 2.0 } else { (lo + hi) / 2.0 }; let y = a + b * x;
    qs(t!(r"Data on ${xn}, and ${yn}, are collected for values of $x$ from ${lo} to ${hi}. The equation of the regression line of $y$ on $x$ is $y=${a}+${b}x$."), vec![
        p_("Which is the explanatory (independent) variable?", mcq(r, t!("The ${xn}"), vec![t!("The ${yn}")]), ms!["B1 $x$, the variable plotted on the horizontal axis"]),
        p_(t!("Estimate $y$ when $x=${x}$, to 3 significant figures."), num(y).sf(3.0), ms![t!(r"B1 $${a}+${b}\times ${x}=${sf(y, 3.0)}$")]),
        p_(t!("What does ${b} tell you?"), mcq(r, t!("For each ${xd}, $y$ increases by ${b} on average"), vec![t!("When $x=0$, $y=${b}$"), t!("For each ${xd}, $y$ increases by ${b}%"), t!("$y$ is always ${b} times as large as $x$")]), ms![t!("B1 The average increase in $y$ for each ${xd}")]),
        p_(t!("Is the line reliable for estimating $y$ when $x=${nm(z)}$?"), mcq(r, if far { "No: this is extrapolation" } else { "Yes: this is interpolation" }, ms![if far { "Yes: the line fits the data" } else { "No: the value was not in the data" }, if far { "No: $y$ should be used to estimate $x$" } else { "No: this is extrapolation" }]), ms![t!(r#"B1 $${nm(z)}$ is ${if far { "outside" } else { "inside" }} the range from ${lo} to ${hi}"#)])], x > lo && x < hi)
}
// ================================================================ 5 Probability
fn prb_calc(r: &mut Rng) -> Q {
    let k = r.below(3); let op = ["sum", "product", "difference"][k]; let f = move |a: i32, b: i32| match k { 0 => a + b, 1 => a * b, _ => (a - b).abs() } as f64; let mut v = vec![]; for a in 1..=6 { for b in 1..=6 { v.push(f(a, b)); } }
    let t = [r.int(8.0, 11.0), r.pick(&[12.0, 15.0, 20.0]), r.int(2.0, 4.0)][k]; let e = [r.int(3.0, 9.0), r.pick(&[4.0, 6.0, 12.0]), r.int(1.0, 4.0)][k]; let (n, m) = (v.iter().filter(|x| **x >= t).count() as f64, v.iter().filter(|x| **x == e).count() as f64);
    qs(t!("Two fair six-sided dice are rolled. The score is the ${op} of the two numbers shown."), vec![
        p_(t!("Find the probability that the score is ${e}."), num(frs(m, 36.0)), ms![t!("M1 Uses a sample space with 36 equally likely outcomes"), t!("A1 $${fr(m, 36.0)}$")]),
        p_(t!("Find the probability that the score is at least ${t}."), num(frs(n, 36.0)), ms![t!("M1 Counts ${n} outcomes out of 36"), t!("A1 $${fr(n, 36.0)}$")]),
        p_(t!("The two dice are rolled twice. Find the probability that the score is at least ${t} both times."), num(frs(n * n, 1296.0)), ms![t!(r"B1 $\left(${fr(n, 36.0)}\right)^2=${fr(n * n, 1296.0)}$")])], n > 0.0 && m > 0.0 && n < 36.0)
}
fn prb_three(r: &mut Rng) -> Q {
    let [a, b, c, d] = [r.int(5.0, 20.0), r.int(3.0, 15.0), r.int(5.0, 20.0), r.int(2.0, 15.0)]; let n = a + b + c + d; let (x, y, who) = r.pick(&[("F", "S", "study French ($F$) and Spanish ($S$)"), ("T", "N", "play tennis ($T$) and netball ($N$)"), ("C", "D", "own a cat ($C$) and a dog ($D$)")]);
    qs(t!("The Venn diagram shows how many of ${n} people ${who}.${dia::venn([x, y], [&js(a), &js(b), &js(c), &js(d)])} One person is chosen at random."), vec![
        p_(t!(r"Find $P(${x}\text{ and }${y})$."), num(frs(b, n)), ms![t!("B1 $${fr(b, n)}$")]),
        p_(t!("Find $P(${x})$."), num(frs(a + b, n)), ms![t!(r"B1 $\frac{${a}+${b}}{${n}}=${fr(a + b, n)}$")]).traps(traps![(frs(a, n), "Include the people in the overlap as well.")]),
        p_(t!(r"Find $P(${x}\text{ or }${y})$."), num(frs(a + b + c, n)), ms![t!("B1 $${fr(a + b + c, n)}$")]),
        p_(t!("Are the events ${x} and ${y} mutually exclusive?"), mcq(r, "No, because some people are in both", ms!["Yes, because the circles are different", "No, because some people are in neither", "Yes, because the probabilities add up to 1"]), ms![t!(r"B1 No: $P(${x}\text{ and }${y})\ne 0$")])], eq((a + b) / n + (b + c) / n - b / n, (a + b + c) / n))
}
fn prb_ind(r: &mut Rng) -> Q {
    let [a, b, c] = r.until(|r| [5.0 * r.int(4.0, 14.0), 5.0 * r.int(4.0, 14.0), 5.0 * r.int(2.0, 7.0)], |&[a, b, c]| a + c < 96.0 && a != b); let f = |x: f64| nm(x / 100.0); let i = a * b / 100.0; let u = a + b - i;
    qs(t!("The events $A$ and $B$ are independent, with $P(A)=${f(a)}$ and $P(B)=${f(b)}$. The events $A$ and $C$ are mutually exclusive, with $P(C)=${f(c)}$."), vec![
        p_(r"Find $P(A\text{ and }B)$.", num(i / 100.0), ms![t!(r"B1 $${f(a)}\times ${f(b)}=${f(i)}$")]),
        p_(r"Find $P(A\text{ or }B)$.", num(u / 100.0), ms![t!(r"M1 $${f(a)}+${f(b)}-${f(i)}$"), t!("A1 $${f(u)}$")]).traps(traps![((a + b) / 100.0, "A and B can happen together, so subtract P(A and B).")]),
        p_(r"Find $P(A\text{ or }C)$.", num((a + c) / 100.0), ms![t!("B1 $${f(a)}+${f(c)}=${f(a + c)}$")]),
        p_(r"Find the probability that neither $A$ nor $B$ occurs.", num((100.0 - u) / 100.0), ms![t!("B1 $1-${f(u)}=${f(100.0 - u)}$")])], eq((100.0 - a) * (100.0 - b) / 100.0, 100.0 - u))
}
fn prb_tree(r: &mut Rng) -> Q {
    let [a, b] = r.until(|r| [r.int(3.0, 9.0), r.int(3.0, 9.0)], |&[a, b]| a != b); let n = a + b; let dd = n * (n - 1.0); let (p, q) = r.pick(&[("red", "blue"), ("green", "yellow"), ("black", "white")]); let (u, v) = (p[..1].to_uppercase(), q[..1].to_uppercase()); let s = |x: f64, y: f64| format!("{x}/{y}");
    let d = dia::tree(&[(u.clone(), s(a, n)), (v.clone(), s(b, n))], &[vec![(u.clone(), s(a - 1.0, n - 1.0)), (v.clone(), s(b, n - 1.0))], vec![(u.clone(), s(a, n - 1.0)), (v.clone(), s(b - 1.0, n - 1.0))]]);
    qs(t!("A bag contains ${a} ${p} and ${b} ${q} counters. Two counters are taken at random, one after the other, without replacement.${d}"), vec![
        p_(t!("Find the probability that both counters are ${p}."), num(frs(a * (a - 1.0), dd)), ms![t!(r"B1 $\frac{${a}}{${n}}\times\frac{${a - 1.0}}{${n - 1.0}}=${fr(a * (a - 1.0), dd)}$")]),
        p_("Find the probability that the counters are different colours.", num(frs(2.0 * a * b, dd)), ms![t!(r"M1 $\frac{${a}}{${n}}\times\frac{${b}}{${n - 1.0}}+\frac{${b}}{${n}}\times\frac{${a}}{${n - 1.0}}$"), t!("A1 $${fr(2.0 * a * b, dd)}$")]).traps(traps![(frs(a * b, dd), "There are two orders: add the probabilities of both.")]),
        p_(t!("Find the probability that at least one counter is ${p}."), num(frs(dd - b * (b - 1.0), dd)), ms![t!("M1 One minus the probability that both are ${q}"), t!("A1 $${fr(dd - b * (b - 1.0), dd)}$")])], eq(a * (a - 1.0) + 2.0 * a * b + b * (b - 1.0), dd))
}
// ================================================================ 6, 7 Distributions and testing
fn bin_cum(r: &mut Rng) -> Q {
    let (n, p) = (r.int(10.0, 40.0), r.pick(&[0.1, 0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.45])); let m = rnd(n * p); let (k, a, b) = (m + r.int(-1.0, 1.0), (m - r.int(1.0, 2.0)).max(1.0), m + r.int(2.0, 3.0)); if k < 1.0 { return Q::retry(); } let c = |x: f64| binCdf(n, p, x); let (x, y, z) = (c(k), 1.0 - c(k + 1.0), c(b - 1.0) - c(a - 1.0));
    let nn = |v: f64| num(v).tol(v * 0.006).show(sf(v, 3.0));
    qs(t!(r"The random variable $X\sim B(${n},\,${p})$. Give your answers to 3 significant figures."), vec![
        p_(t!(r"Find $P(X\le ${k})$."), nn(x), ms![t!("B1 $${sf(x, 3.0)}$")]),
        p_(t!("Find $P(X>${k + 1.0})$."), nn(y), ms![t!(r"M1 $1-P(X\le ${k + 1.0})$"), t!("A1 $${sf(y, 3.0)}$")]).traps(traps![(1.0 - c(k), t!("“More than ${k + 1.0}” leaves out ${k + 1.0} itself."))]),
        p_(t!(r"Find $P(${a}\le X<${b})$."), nn(z), ms![t!(r"M1 $P(X\le ${b - 1.0})-P(X\le ${a - 1.0})$"), t!("A1 $${sf(z, 3.0)}$")]).traps(traps![(c(b) - c(a - 1.0), t!("X < ${b} does not include ${b}.")), (c(b - 1.0) - c(a), t!("X ≥ ${a} does include ${a}."))])], eq((a as i32..b as i32).map(|i| binPdf(n, p, i as f64)).sum::<f64>(), z) && y > 1e-4)
}
fn hyp_lang(r: &mut Rng) -> Q {
    let p = r.pick(&[0.1, 0.2, 0.25, 0.3, 0.4, 0.6]); let (s, w) = r.pick(&[(">", "has increased"), ("<", "has decreased"), (r"\ne ", "has changed")]); let o = |x: &str| t!("$H_0:p=${p}$, $H_1:p${x}${p}$"); let wrong: Vec<String> = [">", "<", r"\ne "].iter().filter(|x| **x != s).map(|x| o(x)).collect();
    let mut v = vec![p_("State suitable hypotheses.", mcq(r, o(s), wrong), ms![t!("B1 ${o(s)}")]), p_("Is this a one-tailed or a two-tailed test?", mc(ms!["One-tailed", "Two-tailed"], if s == r"\ne " { 1.0 } else { 0.0 }), ms![t!(r#"B1 ${if s == r"\ne " { "Two-tailed: a change could be in either direction" } else { "One-tailed: it looks for a change in one direction" }}"#)])];
    v.extend(facts(r, &[("What is the null hypothesis?", "The hypothesis you assume to be correct", &["The hypothesis you are trying to show", "The result of the experiment", "The value that would be rejected"], "The hypothesis assumed to be correct unless the evidence says otherwise"), ("What is the critical region?", "The values of the test statistic that would lead you to reject $H_0$", &["The values of the test statistic that would lead you to accept $H_0$", "The probability of rejecting $H_0$", "The first value outside the acceptance region"], "The values that lead to rejecting the null hypothesis"), ("What is the significance level?", "The probability of rejecting $H_0$ when it is true", &["The probability that $H_0$ is true", "The probability that $H_1$ is true", "The size of the sample"], "The probability of wrongly rejecting the null hypothesis"), ("What is a test statistic?", "The result calculated from the sample that is used to test the hypothesis", &["The proportion in the whole population", "The size of the sample", "The level at which the test is carried out"], "The result of the experiment, found from the sample")], 2));
    qs(t!("In the past, ${nm(p * 100.0)}% of visitors to a website signed up for its newsletter. The site is redesigned, and the owner tests whether the proportion, $p$, ${w}."), v, true)
}
fn hyp_two(r: &mut Rng) -> Q {
    let (n, p, x) = r.until(|r| (r.int(20.0, 50.0), r.pick(&[0.2, 0.3, 0.35, 0.4, 0.5]), r.int(1.0, 40.0)), |&(n, p, x)| { if x > n { return false; } let q = if x > n * p { 1.0 - binCdf(n, p, x - 1.0) } else { binCdf(n, p, x) }; q > 0.004 && q < 0.09 && (q - 0.025).abs() > 0.003 && (x - n * p).abs() > 1.0 });
    let up = x > n * p; let q = if up { 1.0 - binCdf(n, p, x - 1.0) } else { binCdf(n, p, x) }; let rej = q < 0.025; let pc = nm(p * 100.0); let o = |b: bool| if b { t!("Reject $H_0$: there is sufficient evidence to suggest the proportion has changed from ${pc}%") } else { t!("Do not reject $H_0$: there is insufficient evidence to suggest the proportion has changed from ${pc}%") };
    qs(t!(r"A seed company claims that ${pc}% of its seeds produce white flowers. A gardener thinks the proportion is different. Of ${n} seeds chosen at random, ${x} produce white flowers. The gardener tests $H_0:p=${p}$ against $H_1:p\ne ${p}$ at the 5% significance level."), vec![
        p_(t!(r#"Find $P(X${if up { r"\ge" } else { r"\le" }} ${x})$, assuming $H_0$ is true, to 3 significant figures."#), num(q).tol(q * 0.007).show(sf(q, 3.0)), ms![t!(r"M1 Uses $X\sim B(${n},\,${p})$"), t!("A1 $${sf(q, 3.0)}$")]),
        p_("With what probability should this be compared?", num(0.025), ms!["B1 $0.025$: half the significance level, because the test is two-tailed"]).traps(traps![(0.05, "The test is two-tailed, so 5% is split between the two tails.")]),
        p_("What should the gardener conclude?", mcq(r, o(rej), vec![o(!rej), t!("Reject $H_0$: this proves the proportion is not ${pc}%")]), ms![t!(r#"B1 $${sf(q, 3.0)}${if rej { "<" } else { ">" }}0.025$, so ${if rej { "reject" } else { "do not reject" }} $H_0$, with a conclusion in context"#)])], eq(binCdf(n, p, n), 1.0))
}
// ================================================================ 8 Modelling in mechanics
fn mod_con(r: &mut Rng) -> Q {
    let (b, c) = r.pick(&[(0.8, 0.1), (1.0, 0.1), (1.2, 0.1), (0.8, 0.08), (1.2, 0.12), (1.6, 0.2)]); let h0 = r.pick(&[1.5, 1.8, 2.0]); let x = r.int(1.0, 3.0); let h = h0 + b * x - c * x * x; let t = b / (2.0 * c); let top = h0 + b * t / 2.0; let end = t + (t * t + h0 / c).sqrt();
    qs(t!(r"The height, $h$ metres, of a ball is modelled by $h=${h0}+${b}x-${c}x^2$, where $x$ metres is the horizontal distance from the thrower."), vec![
        p_(t!("Find the height of the ball when $x=${x}$."), num(round(h, 6.0)).unit("m"), ms![t!("B1 $${nm(h)}$ m")]),
        p_("Find the greatest height of the ball.", num(round(top, 6.0)).unit("m"), ms![t!("M1 The greatest height is when $x=${nm(t)}$, by completing the square or differentiating"), t!("A1 $${nm(top)}$ m")]),
        p_("Find the horizontal distance the ball has travelled when it reaches the ground, to 3 significant figures.", num(end).sf(3.0).unit("m"), ms!["M1 Sets $h=0$ and solves the quadratic", t!("A1 $${sf(end, 3.0)}$ m, rejecting the negative root")]),
        p_(t!("Why is the model not valid for $x=${end.ceil() + 3.0}$?"), mcq(r, "The height would be negative, but the ball has already landed", ms!["The ball would be too high", "The ball would have turned round", "Quadratic models only work for small numbers"]), ms!["B1 The model gives a negative height, which is impossible"])], (h0 + b * end - c * end * end).abs() < 1e-9 && h0 + b * (end.ceil() + 3.0) - c * pw(end.ceil() + 3.0, 2.0) < 0.0)
}
const WORDS: &[Fact] = &[
    ("An object is modelled as a particle. What does this allow you to assume?", "Its mass acts at a single point, and air resistance and rotation can be ignored", &["It has no mass", "It does not move", "It is made of one material"], "Mass concentrated at one point; no rotation or air resistance"),
    ("A string is described as light. What does this allow you to assume?", "It has no mass, so the tension is the same throughout", &["It does not stretch", "It is thin", "It has no friction with the pulley"], "The string's mass is ignored, so the tension is the same at both ends"),
    ("A string is described as inextensible. What does this allow you to assume?", "The objects it connects have the same acceleration", &["The tension is zero", "It has no mass", "It can go slack"], "It does not stretch, so connected objects move with the same acceleration"),
    ("A surface is described as smooth. What does this allow you to assume?", "There is no friction", &["The normal reaction is zero", "The surface is horizontal", "The object is light"], "There is no friction between the surface and an object on it"),
    ("A surface is described as rough. What does this tell you?", "Friction acts if an object moves or tends to move on it", &["There is no normal reaction", "The object cannot move", "The surface is sloping"], "Objects in contact with it experience friction if they move or tend to move"),
    ("A beam is described as uniform. What does this allow you to assume?", "Its weight acts at its mid-point", &["It has no weight", "It cannot bend", "It is horizontal"], "Its mass is evenly distributed, so the weight acts at the centre"),
    ("A bead slides on a wire. What is a bead, in modelling?", "A particle with a hole in it for threading on to a wire or string", &["A light object with no mass", "An object fixed in one position", "A large sphere"], "A particle that can move along a wire or string threaded through it"),
    ("A pulley is described as smooth. What does this allow you to assume?", "The tension in the string is the same on both sides of it", &["The string is light", "The pulley is fixed", "Both particles have the same mass"], "No friction at the pulley, so the tension is the same on each side"),
    ("What does it mean to ignore air resistance for a falling ball?", "The only force acting on it is its weight", &["It falls at constant speed", "It has no mass", "Its acceleration increases"], "Weight is the only force, so the acceleration is constant"),
    ("A rod is modelled as rigid. What does this allow you to assume?", "It does not bend", &["It has no weight", "It is uniform", "It is smooth"], "It keeps its shape and does not bend")];
fn mod_ass(r: &mut Rng) -> Q { let n = r.int(3.0, 4.0) as usize; qs("These questions are about the assumptions made when modelling in mechanics.", facts(r, WORDS, n), true) }
fn mod_unit(r: &mut Rng) -> Q {
    let (k, d, m, c) = (18.0 * r.int(1.0, 7.0), r.int(2.0, 12.0) / 2.0 + 0.2, r.int(5.0, 95.0) * 10.0, r.int(2.0, 12.0)); let s = facts(r, &[("Which of these is a scalar quantity?", "Distance", &["Displacement", "Velocity", "Weight"], "Distance has size but no direction"), ("Which of these is a vector quantity?", "Acceleration", &["Speed", "Mass", "Time"], "Acceleration has both size and direction"), ("What is the SI unit of force, in base units?", "kg m s⁻²", &["kg m s⁻¹", "kg m² s⁻²", "g m s⁻²"], "One newton is 1 kg m s⁻²"), ("Which of these is a vector quantity?", "Weight", &["Mass", "Distance", "Speed"], "Weight is a force, which has a direction")], 1);
    let mut v = vec![p_(t!("Convert ${k} km h⁻¹ to m s⁻¹."), num(k / 3.6).tol(1e-6).show(nm(k / 3.6)).unit("m s⁻¹"), ms![t!(r"M1 $${k}\times 1000\div 3600$"), t!("A1 ${nm(k / 3.6)} m s⁻¹")]), p_(t!("Convert ${nm(d)} km to metres."), num(rnd(d * 1000.0)).unit("m"), ms![t!("B1 ${rnd(d * 1000.0)} m")]), p_(t!("Convert ${m} g to kilograms."), num(m / 1000.0).unit("kg"), ms![t!("B1 ${nm(m / 1000.0)} kg")]), p_(t!("Convert ${c} g cm⁻³ to kg m⁻³."), num(c * 1000.0).unit("kg m⁻³"), ms![t!(r"M1 Divides by 1000 for grams and multiplies by $100^3$ for cm³"), t!("A1 ${c * 1000.0} kg m⁻³")])];
    v.extend(s); qs("Convert each quantity to the units given.", v, is_int(k / 3.6 * 2.0))
}
fn mod_vec(r: &mut Rng) -> Q {
    let (a, b, h) = r.pick(&[(3.0, 4.0, 5.0), (5.0, 12.0, 13.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0), (6.0, 8.0, 10.0)]); let (s, u) = (r.pick(&[1.0, -1.0]), r.pick(&[1.0, -1.0])); let (x, y) = (a * s, b * u); let t = r.int(3.0, 9.0); let br = ((x as f64).atan2(y) * DEG + 360.0) % 360.0;
    qs(t!(r"A drone flies with constant velocity $(${ijk(&[x, y])})$ m s⁻¹, where $\mathbf{i}$ is due east and $\mathbf{j}$ is due north."), vec![
        p_("Find the speed of the drone.", num(h).unit("m s⁻¹"), ms![t!(r"B1 $\sqrt{${a * a}+${b * b}}=${h}$ m s⁻¹")]),
        p_("Find the bearing on which it flies, to the nearest degree.", num(rnd(br)).tol(0.6).unit("°"), ms![t!(r"M1 Uses $\tan^{-1}$ of a ratio of $${a}$ and $${b}$"), t!(r#"A1 $${pad(&js(rnd(br)), 3, '0')}°$"#)]),
        p_(t!("Find its displacement after ${t} seconds, as a vector."), vec_(&[x * t, y * t]).unit("m"), ms![t!("B1 $(${ijk(&[x * t, y * t])})$ m")]),
        p_(t!("Find the distance it travels in ${t} seconds."), num(h * t).unit("m"), ms![t!(r"B1 $${h}\times ${t}=${h * t}$ m")])], eq(h * dsin(br) + 50.0, x + 50.0) && eq(h * dcos(br) + 50.0, y + 50.0))
}
// ================================================================ 9 Constant acceleration
fn kin_st(r: &mut Rng) -> Q {
    let (v1, v2) = r.until(|r| (r.int(4.0, 9.0), r.int(3.0, 12.0)), |&(a, b)| a != b); let (t1, w, k) = (10.0 * r.int(3.0, 9.0), 10.0 * r.int(1.0, 4.0), r.int(1.0, 3.0)); let d = v1 * t1 * v2 * k / (v2 * k); let t3 = d / v2; if !is_int(t3 / 2.0) { return Q::retry(); } let (t2, te) = (t1 + w, t1 + w + t3); let av = 2.0 * d / te;
    qs(t!(r#"A cyclist rides in a straight line from $O$, stops, and then returns to $O$. The displacement–time graph of the journey is shown.${dia::lines(&[[0.0, 0.0], [t1, d], [t2, d], [te, 0.0]], "s (m)", "t (s)")}"#), vec![
        p_("Find the velocity of the cyclist in the first stage.", num(v1).unit("m s⁻¹"), ms![t!(r"B1 $\frac{${d}}{${t1}}=${v1}$ m s⁻¹")]),
        p_("For how long is the cyclist at rest?", num(w).unit("s"), ms![t!("B1 ${w} s, where the graph is horizontal")]),
        p_("Find the velocity of the cyclist on the return journey.", num(-v2).unit("m s⁻¹"), ms![t!(r"M1 Gradient $=\frac{0-${d}}{${te}-${t2}}$"), t!("A1 $-${v2}$ m s⁻¹")]),
        p_("Find the average speed for the whole journey, to 3 significant figures.", num(av).sf(3.0).unit("m s⁻¹"), ms![t!(r"M1 Total distance over total time: $\frac{${2.0 * d}}{${te}}$"), t!("A1 $${sf(av, 3.0)}$ m s⁻¹")]).traps(traps![(0.0, "That is the average velocity. Speed uses the distance travelled.")])], eq(v2 * (te - t2), d))
}
fn kin_suv2(r: &mut Rng) -> Q {
    let [u, a, t] = r.until(|r| [r.int(2.0, 15.0), r.pick(&[0.5, 1.0, 1.5, 2.0, 2.5, 3.0]), 2.0 * r.int(2.0, 6.0)], |&[u, a, t]| is_int(u + a * t)); let v = u + a * t; let s = (u + v) * t / 2.0; let h = s / 2.0; let vm = (u * u + 2.0 * a * h).sqrt(); let tm = (vm - u) / a;
    qs(t!("A motorbike travels along a straight road with constant acceleration. It passes a sign with speed ${u} m s⁻¹ and passes a bridge ${nm(s)} m further on with speed ${v} m s⁻¹."), vec![
        p_("Find the acceleration.", num(a).unit("m s⁻²"), ms![t!(r"M1 $v^2=u^2+2as$: $${v}^2=${u}^2+2a\times ${nm(s)}$"), t!("A1 $a=${a}$ m s⁻²")]),
        p_("Find the speed half-way between the sign and the bridge, to 3 significant figures.", num(vm).sf(3.0).unit("m s⁻¹"), ms![t!(r"M1 $v^2=${u}^2+2\times ${a}\times ${nm(h)}$"), t!("A1 $${sf(vm, 3.0)}$ m s⁻¹")]).traps(traps![((u + v) / 2.0, "That is the speed half-way through the time, not half-way along the distance.")]),
        p_("Find the time taken to travel the first half of the distance, to 3 significant figures.", num(tm).tol(tm * 0.008).show(sf(tm, 3.0)).unit("s"), ms![t!(r"M1 $${nm(h)}=${u}t+\frac{1}{2}\times ${a}t^2$, or $v=u+at$ with the speed found"), t!("A1 $${sf(tm, 3.0)}$ s")])], eq(u * tm + a * tm * tm / 2.0, h) && eq(v * v, u * u + 2.0 * a * s))
}
// ================================================================ 10 Forces and motion
fn frc_diag(r: &mut Rng) -> Q {
    let (m, p, q) = r.until(|r| (r.int(2.0, 12.0), r.int(10.0, 60.0), r.int(5.0, 50.0)), |&(_, p, q)| p > q + 4.0); let w = m * G; let a = (p - q) / m;
    qs(t!(r#"The diagram shows the forces on a box of mass ${m} kg on rough horizontal ground. It is pulled to the right by a horizontal force of ${p} N, and friction has magnitude ${q} N. Take $g=9.8$ m s⁻².${dia::forces(&[(0.0, t!("${p} N")), (180.0, t!("${q} N")), (90.0, "R".to_string()), (270.0, t!("${m}g N"))])}"#), vec![
        p_(r"Find the magnitude of the normal reaction, $R$.", mech(w, "N"), ms![t!("M1 Vertical forces balance: $R=${m}g$"), t!("A1 $${sf(w, 3.0)}$ N")]),
        p_("Find the resultant force on the box.", num(p - q).unit("N"), ms![t!("B1 $${p}-${q}=${p - q}$ N to the right")]),
        p_("Find the acceleration of the box, to 3 significant figures.", num(a).sf(3.0).unit("m s⁻²"), ms![t!("M1 $${p - q}=${m}a$"), t!("A1 $${sf(a, 3.0)}$ m s⁻²")]),
        p_(t!("The pulling force is changed so that the box moves at constant velocity, with the same friction. Find the new pulling force."), num(q).unit("N"), ms![t!("B1 ${q} N: the resultant force must be zero")])], eq(m * a + q, p))
}
fn frc_ij(r: &mut Rng) -> Q {
    let [a, b, c, d] = r.until(|r| [r.nz(-9.0, 9.0), r.nz(-9.0, 9.0), r.nz(-9.0, 9.0), r.nz(-9.0, 9.0)], |&[a, b, c, d]| a + c != 0.0 && b + d != 0.0 && (a + c).abs() != (b + d).abs()); let (x, y) = (a + c, b + d); let m = hyp(&[x, y]); let th = (y.abs() / x.abs()).atan() * DEG; let w = if x > 0.0 { th } else { 180.0 - th };
    qs(t!(r"The forces $\mathbf{F}_1=(${ijk(&[a, b])})$ N, $\mathbf{F}_2=(${ijk(&[c, d])})$ N and $\mathbf{F}_3=(p\mathbf{i}+q\mathbf{j})$ N act on a particle."), vec![
        p_(r"Find the resultant of $\mathbf{F}_1$ and $\mathbf{F}_2$.", vec_(&[x, y]).unit("N"), ms![t!("B1 $(${ijk(&[x, y])})$ N")]),
        p_("Find the magnitude of this resultant, to 3 significant figures.", num(m).sf(3.0).unit("N"), ms![t!(r"B1 $\sqrt{${x * x}+${y * y}}=${sf(m, 3.0)}$ N")]),
        p_(r"Find the angle between this resultant and the vector $\mathbf{i}$, to 1 decimal place.", num(w).dp(1.0).unit("°"), ms![t!(r"M1 $\tan^{-1}\frac{${y.abs()}}{${x.abs()}}=${dp(th, 1.0)}°$"), t!("A1 $${dp(w, 1.0)}°$")]),
        p_(r"The particle is in equilibrium. Find $\mathbf{F}_3$.", vec_(&[-x, -y]).unit("N"), ms![t!("B1 $(${ijk(&[-x, -y])})$ N, so that the three forces add up to zero")])], eq(m * dcos(w) + 30.0, x + 30.0))
}
fn frc_acc(r: &mut Rng) -> Q {
    let (m, a, res, u) = (100.0 * r.int(8.0, 18.0), r.int(5.0, 25.0) / 10.0, 50.0 * r.int(4.0, 12.0), r.int(0.0, 12.0)); let d = rnd(m * a + res); let v = u + r.int(8.0, 18.0); let s = (v * v - u * u) / (2.0 * a); let b = res / m; let t = v / b;
    let start = if u == 0.0 { "from rest".to_string() } else { t!("from a speed of ${u} m s⁻¹") };
    qs(t!("A car of mass ${m} kg moves along a straight horizontal road. Its engine gives a constant driving force of ${d} N, and the total resistance to motion is constant at ${res} N."), vec![
        p_("Find the acceleration of the car.", num(round(a, 6.0)).unit("m s⁻²"), ms![t!("M1 $${d}-${res}=${m}a$"), t!("A1 $a=${nm(a)}$ m s⁻²")]),
        p_(t!("Find the distance in which the car reaches ${v} m s⁻¹ ${start}, to 3 significant figures."), num(s).sf(3.0).unit("m"), ms![t!(r"M1 $${v}^2=${u}^2+2\times ${nm(a)}s$"), t!("A1 $${sf(s, 3.0)}$ m")]),
        p_(t!("At ${v} m s⁻¹ the engine is switched off. Assuming the resistance stays the same, find the time taken for the car to stop, to 3 significant figures."), num(t).sf(3.0).unit("s"), ms![t!(r"M1 Deceleration $=\frac{${res}}{${m}}=${sf(b, 3.0)}$ m s⁻²"), t!("A1 $${sf(t, 3.0)}$ s")])], eq(d, m * a + res) && eq(v - b * t + 9.0, 9.0))
}
// ================================================================ 11 Variable acceleration
fn kin_fun(r: &mut Rng) -> Q {
    let [a, b, k] = r.until(|r| [r.int(1.0, 4.0), r.int(3.0, 7.0), r.int(1.0, 2.0)], |&[a, b, _]| a < b); let s = move |t: f64| k * t * (t - a) * (t - b); let e = poly_in(&[k, -k * (a + b), k * a * b, 0.0], "t"); let (t1, t2) = (b + 1.0, r.int(1.0, b)); if t2 == a || t2 == b { return Q::retry(); }
    qs(t!(r"A particle $P$ moves in a straight line. At time $t$ seconds its displacement from a fixed point $O$ is $s$ metres, where $s=${e}$, $t\ge 0$."), vec![
        p_(t!("Find the displacement of $P$ from $O$ when $t=${t2}$."), num(s(t2)).unit("m"), ms![t!("B1 $${s(t2)}$ m")]),
        p_(r"Find the other times at which $P$ is at $O$, apart from $t=0$.", set(vals![a, b]).pre("t=").unit("s"), ms![t!("M1 $${co(k)}t(t^2-${a + b}t+${a * b})=0$"), t!("A1 $t=${a}$ and $t=${b}$")]),
        p_(t!("Find the distance between the positions of $P$ when $t=${t2}$ and $t=${t1}$."), num((s(t1) - s(t2)).abs()).unit("m"), ms![t!("M1 $s=${s(t1)}$ when $t=${t1}$"), t!("A1 $${s(t1)}-(${s(t2)})=${(s(t1) - s(t2)).abs()}$ m")])], eq(val(&t!("${k}*${t2}^3-${k * (a + b)}*${t2}^2+${k * a * b}*${t2}")) + 99.0, s(t2) + 99.0)).keep(s(t1) > s(t2))
}
fn kin_max(r: &mut Rng) -> Q {
    let [c, t0, u] = [r.int(1.0, 3.0), r.int(2.0, 6.0), r.int(0.0, 8.0)]; let v = move |t: f64| u + 2.0 * c * t0 * t - c * t * t; let te = t0 + (t0 * t0 + u / c).sqrt(); if !is_int(te) { return Q::retry(); } let s = |t: f64| u * t + c * t0 * t * t - c * t * t * t / 3.0;
    let e = t!(r#"${if u == 0.0 { String::new() } else { js(u) + "+" }}${2.0 * c * t0}t-${co(c)}t^2"#);
    qs(t!(r"A particle starts from a point $O$ and moves in a straight line. After $t$ seconds its velocity is $v$ m s⁻¹, where $v=${e}$, $0\le t\le ${te}$."), vec![
        p_("Find the time at which the velocity is greatest.", num(t0).unit("s"), ms![t!(r"M1 $\frac{dv}{dt}=${2.0 * c * t0}-${2.0 * c}t=0$"), t!("A1 $t=${t0}$")]),
        p_("Find the greatest velocity.", num(v(t0)).unit("m s⁻¹"), ms![t!("B1 $${v(t0)}$ m s⁻¹")]),
        p_("Show that this is a maximum.", written(), ms![t!(r"B1 $\frac{d^2v}{dt^2}=-${2.0 * c}<0$, so it is a maximum")]),
        p_(t!("Find the distance from $O$ when the particle comes to rest at $t=${te}$."), num(frs(3.0 * u * te + 3.0 * c * t0 * te * te - c * te * te * te, 3.0)).unit("m"), ms![t!(r"M1 Integrates $v$ from $0$ to $${te}$"), t!("A1 $${fr(3.0 * u * te + 3.0 * c * t0 * te * te - c * te * te * te, 3.0)}$ m")])], v(te).abs() < 1e-9 && eq(integrate(v, 0.0, te), s(te)))
}
fn kin_int(r: &mut Rng) -> Q {
    let [p, q, u, t] = [r.int(1.0, 3.0), r.nz(-5.0, 6.0), r.int(0.0, 9.0), r.int(2.0, 4.0)]; let v = move |t: f64| p * t * t * 3.0 + q * t + u; let s = |t: f64| p * t * t * t + q * t * t / 2.0 + u * t; let ve = poly_in(&[3.0 * p, q, u], "t"); if (0..40).any(|i| v(i as f64 * t / 40.0) < 0.0) { return Q::retry(); }
    qs(t!(r#"A particle moves in a straight line so that at time $t$ seconds its acceleration is $(${poly_in(&[6.0 * p, q], "t")})$ m s⁻². When $t=0$ it passes through $O$ with velocity ${u} m s⁻¹."#), vec![
        p_(r"Find an expression for the velocity, $v$ m s⁻¹, in terms of $t$.", expr(&ve).vars(&["t"]).pre("v="), ms!["M1 Integrates the acceleration", t!("M1 Uses $v=${u}$ when $t=0$ to find the constant"), t!("A1 $v=${ve}$")]),
        p_(t!("Find the velocity when $t=${t}$."), num(v(t)).unit("m s⁻¹"), ms![t!("B1 $${v(t)}$ m s⁻¹")]),
        p_(t!("Find the displacement from $O$ when $t=${t}$."), num(s(t)).unit("m"), ms!["M1 Integrates the velocity", t!(r#"A1 $s=${co(p)}t^3${if q == 0.0 { String::new() } else { (if q > 0.0 { "+" } else { "-" }).to_string() + &fr(q.abs(), 2.0) + "t^2" }}${if u == 0.0 { String::new() } else { sg(u) + "t" }}$"#), t!("A1 $${nm(s(t))}$ m")])], eq(integrate(v, 0.0, t), s(t)))
}
fn kin_ca(r: &mut Rng) -> Q {
    let [a, u, s0] = [2.0 * r.nz(-4.0, 5.0), r.int(2.0, 12.0), r.int(1.0, 9.0)]; let (ve, se) = (poly_in(&[a, u], "t"), poly_in(&[a / 2.0, u, s0], "t")); let t = r.int(3.0, 8.0); let s = a / 2.0 * t * t + u * t;
    qs(t!(r"A particle moves in a straight line with constant acceleration $${a}$ m s⁻². When $t=0$ its velocity is ${u} m s⁻¹ and its displacement from $O$ is ${s0} m."), vec![
        p_(r"Use integration to find $v$ in terms of $t$.", expr(&ve).vars(&["t"]).pre("v="), ms![t!(r"M1 $v=\int ${a}\,dt=${a}t+c$"), t!("A1 $v=${ve}$")]),
        p_(r"Use integration to find the displacement, $s$, from $O$ in terms of $t$.", expr(&se).vars(&["t"]).pre("s="), ms![t!(r"M1 $s=\int(${ve})\,dt$"), t!("M1 Uses $s=${s0}$ when $t=0$"), t!("A1 $s=${se}$")]),
        p_(t!(r"Check your answer using $s=ut+\frac{1}{2}at^2$: find the change in displacement in the first ${t} seconds."), num(s).unit("m"), ms![t!(r"B1 $${u}\times ${t}+\frac{1}{2}\times(${a})\times ${t}^2=${s}$ m")])], eq(integrate(|t| a * t + u, 0.0, t) + 500.0, s + 500.0))
}

pub const LIST: &[T] = &[
    T("smp-pop", 1, 'c', smp_pop), T("smp-sys", 1, 'c', smp_sys), T("smp-non", 1, 'c', smp_non), T("smp-type", 1, 'c', smp_type), T("lds-calc", 1, 'e', lds_calc), T("loc-cen", 1, 'c', loc_cen), T("loc-pct", 2, 'e', loc_pct), T("spr-ipr", 2, 'e', spr_ipr), T("spr-code", 2, 'e', spr_code),
    T("out-sd", 1, 'e', out_sd), T("rep-box", 1, 'e', rep_box), T("rep-cum", 2, 'e', rep_cum), T("rep-hist", 2, 'e', rep_hist), T("rep-cmp", 1, 'c', rep_cmp), T("cor-scat", 1, 'c', cor_scat), T("cor-line", 1, 'e', cor_line),
    T("prb-calc", 1, 'c', prb_calc), T("prb-three", 1, 'e', prb_three), T("prb-ind", 1, 'c', prb_ind), T("prb-tree", 1, 'e', prb_tree), T("bin-cum", 1, 'c', bin_cum), T("hyp-lang", 1, 'c', hyp_lang), T("hyp-two", 2, 'e', hyp_two),
    T("mod-con", 1, 'e', mod_con), T("mod-ass", 1, 'c', mod_ass), T("mod-unit", 1, 'c', mod_unit), T("mod-vec", 1, 'e', mod_vec), T("kin-st", 1, 'e', kin_st), T("kin-suv2", 2, 'e', kin_suv2), T("frc-diag", 1, 'c', frc_diag), T("frc-ij", 1, 'e', frc_ij), T("frc-acc", 2, 'e', frc_acc),
    T("kin-fun", 1, 'e', kin_fun), T("kin-max", 2, 'e', kin_max), T("kin-int", 2, 'e', kin_int), T("kin-ca", 1, 'e', kin_ca)];
