//! The course, laid out like the Pearson Edexcel textbooks: four books, 45 chapters and their
//! sections. Each section names the question types that practise it.
use crate::bank;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Book { pub id: &'static str, pub name: &'static str, pub short: &'static str, pub yr: &'static str }
pub const BOOKS: [Book; 4] = [
    Book { id: "p1", name: "Pure Mathematics Year 1", short: "Pure 1", yr: "AS" }, Book { id: "s1", name: "Statistics and Mechanics Year 1", short: "Applied 1", yr: "AS" },
    Book { id: "p2", name: "Pure Mathematics Year 2", short: "Pure 2", yr: "A2" }, Book { id: "s2", name: "Statistics and Mechanics Year 2", short: "Applied 2", yr: "A2" }];
pub const STRANDS: [(&str, &str); 3] = [("pure", "Pure"), ("stats", "Statistics"), ("mech", "Mechanics")];
pub fn strand_name(s: &str) -> &'static str { STRANDS.iter().find(|x| x.0 == s).map_or("", |x| x.1) }

pub type Sec = (&'static str, &'static [&'static str]);
/// One chapter. `pre`: chapters to finish first. `old`: units of the first version, for moving saved progress.
pub struct Ch { pub id: &'static str, pub name: &'static str, pub s: &'static str, pub w: f64, pub pre: &'static [&'static str], pub reward: (&'static str, &'static str), pub spec: &'static str, pub old: &'static [&'static str], pub notes: &'static [&'static str], pub secs: &'static [Sec] }
impl Ch {
    pub fn n(&self) -> &'static str { &self.id[3..] }
    pub fn book(&self) -> &'static Book { BOOKS.iter().find(|b| b.id == &self.id[..2]).unwrap() }
    pub fn yr(&self) -> &'static str { self.book().yr }
    /// "Pure 1, chapter 3"
    pub fn label(&self) -> String { format!("{}, chapter {}", self.book().short, self.n()) }
    /// "Trigonometry (5.1, 5.3)" for each specification topic covered.
    pub fn spec_text(&self) -> String {
        let names = if self.s == "pure" { SPEC_PURE } else { SPEC_APPLIED }; let mut g: Vec<(usize, Vec<&str>)> = vec![];
        for r in self.spec.split(' ') { let k: usize = r.split('.').next().unwrap().parse().unwrap(); match g.iter_mut().find(|e| e.0 == k) { Some(e) => e.1.push(r), None => g.push((k, vec![r])) } }
        g.iter().map(|(k, r)| format!("{} ({})", names[k - 1], r.join(", "))).collect::<Vec<_>>().join("; ")
    }
}
/// Topic names in the 9MA0 specification. Paper 3 topics are numbered from 1 again.
const SPEC_PURE: &[&str] = &["Proof", "Algebra and functions", "Coordinate geometry in the (x, y) plane", "Sequences and series", "Trigonometry", "Exponentials and logarithms", "Differentiation", "Integration", "Numerical methods", "Vectors"];
const SPEC_APPLIED: &[&str] = &["Statistical sampling", "Data presentation and interpretation", "Probability", "Statistical distributions", "Statistical hypothesis testing", "Quantities and units in mechanics", "Kinematics", "Forces and Newton’s laws", "Moments"];

pub const CHAPTERS: &[Ch] = &[
// ================================================================ Pure Mathematics Year 1
Ch { id: "p1-1", name: "Algebraic expressions", s: "pure", w: 1.0, pre: &[], reward: ("mode", "clinic"), spec: "2.1 2.2", old: &["alg"], notes: &[
    r"Index laws: $a^m\times a^n=a^{m+n}$, $a^m\div a^n=a^{m-n}$, $(a^m)^n=a^{mn}$.",
    r"Negative and fractional powers: $a^{-n}=\frac{1}{a^n}$ and $a^{\frac{m}{n}}=\left(\sqrt[n]{a}\right)^m$. Anything (except 0) to the power 0 is 1.",
    r"Factorise fully: take out common factors first, then look for a quadratic or the difference of two squares, $x^2-y^2=(x+y)(x-y)$.",
    r"Surds: $\sqrt{ab}=\sqrt{a}\sqrt{b}$. Simplify by taking out the largest square factor.",
    r"Rationalise $\frac{1}{a+\sqrt{b}}$ by multiplying top and bottom by $a-\sqrt{b}$."],
  secs: &[("Index laws", &["alg-idx"]), ("Expanding brackets", &["ex-brk"]), ("Factorising", &["ex-fac"]), ("Negative and fractional indices", &["idx-frac", "alg-idxeq", "alg-idx"]), ("Surds", &["srd-simp"]), ("Rationalising denominators", &["alg-surd"])] },
Ch { id: "p1-2", name: "Quadratics", s: "pure", w: 2.0, pre: &["p1-1"], reward: ("title", "Completer of Squares"), spec: "2.3 2.11", old: &["alg", "eqs"], notes: &[
    r"Quadratic formula: $x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$.",
    r"Completing the square: $x^2+bx+c=\left(x+\frac{b}{2}\right)^2-\left(\frac{b}{2}\right)^2+c$. The turning point of $a(x+p)^2+q$ is $(-p,\,q)$.",
    r"Discriminant $b^2-4ac$: positive gives two distinct real roots, zero gives one repeated root, negative gives none.",
    r"Look for hidden quadratics: $x^4-5x^2+4$ is a quadratic in $x^2$.",
    r"To sketch a quadratic, find the shape, the intercepts with both axes and the turning point."],
  secs: &[("Solving quadratic equations", &["qua-form", "alg-hidden"]), ("Completing the square", &["alg-cts"]), ("Functions", &["qua-fn", "alg-hidden"]), ("Quadratic graphs", &["qua-graph", "alg-cts"]), ("The discriminant", &["eqs-disc"]), ("Modelling with quadratics", &["qua-mod"])] },
Ch { id: "p1-3", name: "Equations and inequalities", s: "pure", w: 2.0, pre: &["p1-2"], reward: ("title", "Discriminant Detective"), spec: "2.4 2.5", old: &["eqs"], notes: &[
    r"Line meets curve: substitute the linear equation into the quadratic one, then find both variables for each solution.",
    r"After substituting, the discriminant tells you whether the line cuts the curve twice, touches it, or misses it.",
    r"Quadratic inequality: find the critical values and sketch. For $a>0$, “less than 0” is between the roots; “greater than 0” is outside them.",
    r"Outside the roots needs two separate inequalities joined with “or”.",
    r"Multiplying or dividing an inequality by a negative number reverses its direction.",
    r"On a graph, a solid line means $\le$ or $\ge$ and a dashed line means $<$ or $>$."],
  secs: &[("Linear simultaneous equations", &["sim-lin"]), ("Quadratic simultaneous equations", &["eqs-sim"]), ("Simultaneous equations on graphs", &["sim-graph", "eqs-tan"]), ("Linear inequalities", &["inq-lin"]), ("Quadratic inequalities", &["eqs-ineq", "eqs-both"]), ("Inequalities on graphs", &["inq-graph"]), ("Regions", &["inq-reg"])] },
Ch { id: "p1-4", name: "Graphs and transformations", s: "pure", w: 2.0, pre: &["p1-3"], reward: ("mode", "sprint"), spec: "2.7 2.9", old: &["gra"], notes: &[
    r"A repeated factor $(x-a)^2$ makes a curve touch the $x$-axis at $a$; a single factor makes it cross.",
    r"$y=\frac{k}{x}$ has asymptotes $x=0$ and $y=0$. Both branches of $y=\frac{k}{x^2}$ are on the same side of the $x$-axis.",
    r"The solutions of $f(x)=g(x)$ are the $x$-coordinates where the two graphs meet.",
    r"$y=f(x)+a$ moves up $a$; $y=f(x+a)$ moves <b>left</b> $a$. Asymptotes move too.",
    r"$y=af(x)$ stretches vertically, scale factor $a$; $y=f(ax)$ stretches horizontally, scale factor $\frac{1}{a}$.",
    r"$y=-f(x)$ reflects in the $x$-axis; $y=f(-x)$ reflects in the $y$-axis."],
  secs: &[("Cubic graphs", &["gra-cubic"]), ("Quartic graphs", &["gra-quart"]), ("Reciprocal graphs", &["gra-recip"]), ("Points of intersection", &["gra-int"]), ("Translating graphs", &["gra-shift", "gra-recip"]), ("Stretching graphs", &["gra-stretch"]), ("Transforming functions", &["gra-tp"])] },
Ch { id: "p1-5", name: "Straight line graphs", s: "pure", w: 1.0, pre: &["p1-1"], reward: ("title", "Straight Shooter"), spec: "3.1", old: &["lin"], notes: &[
    r"Gradient $m=\frac{y_2-y_1}{x_2-x_1}$. Line through $(x_1,\,y_1)$: $y-y_1=m(x-x_1)$.",
    r"Parallel lines have equal gradients. Perpendicular gradients multiply to $-1$.",
    r"Distance between two points: $\sqrt{(x_2-x_1)^2+(y_2-y_1)^2}$.",
    r"For the area of a triangle on axes, use the axis intercepts as the base and height.",
    r"In a linear model, the gradient is a rate (per unit of $x$) and the intercept is the starting value."],
  secs: &[("y = mx + c", &["lin-grad"]), ("Equations of straight lines", &["lin-eqn"]), ("Parallel and perpendicular lines", &["lin-pp", "lin-perp"]), ("Length and area", &["lin-area"]), ("Modelling with straight lines", &["lin-mod", "gra-prop"])] },
Ch { id: "p1-6", name: "Circles", s: "pure", w: 2.0, pre: &["p1-3", "p1-5"], reward: ("theme", "blueprint"), spec: "3.2", old: &["lin"], notes: &[
    r"The perpendicular bisector of $AB$ passes through the mid-point of $AB$ and has gradient $-\frac{1}{m}$.",
    r"Circle, centre $(a,\,b)$, radius $r$: $(x-a)^2+(y-b)^2=r^2$. Complete the square twice to find them.",
    r"Substitute a line into a circle: two solutions cut, one touches (a tangent), none misses.",
    r"A tangent is perpendicular to the radius at the point of contact.",
    r"The perpendicular from the centre to a chord bisects the chord.",
    r"The angle in a semicircle is $90°$, so a right-angled triangle in a circle has a diameter as its hypotenuse."],
  secs: &[("Midpoints and perpendicular bisectors", &["lin-perp"]), ("Equation of a circle", &["lin-circ", "lin-diam"]), ("Intersections of straight lines and circles", &["cir-line"]), ("Use tangent and chord properties", &["lin-circ"]), ("Circles and triangles", &["cir-tri", "lin-diam"])] },
Ch { id: "p1-7", name: "Algebraic methods", s: "pure", w: 2.0, pre: &["p1-2"], reward: ("title", "Factor Theorist"), spec: "1.1 2.6", old: &["pol"], notes: &[
    r"Simplify an algebraic fraction by factorising the top and bottom, then cancelling common <b>factors</b>, never single terms.",
    r"Factor theorem: $(x-a)$ is a factor of $f(x)$ exactly when $f(a)=0$. For $(ax-b)$ test $f\left(\frac{b}{a}\right)$.",
    r"Once you have one linear factor of a cubic, divide to get a quadratic and factorise that.",
    r"Proof by deduction: write evens as $2n$, odds as $2n+1$, and finish with a clear conclusion.",
    r"Proof by exhaustion: split into cases that cover everything, and check each one.",
    r"One counter-example is enough to disprove a statement."],
  secs: &[("Algebraic fractions", &["par-simp"]), ("Dividing polynomials", &["pol-quot"]), ("The factor theorem", &["pol-fact", "pol-unk"]), ("Mathematical proof", &["prf-ded", "pol-proof"]), ("Methods of proof", &["prf-exh"])] },
Ch { id: "p1-8", name: "The binomial expansion", s: "pure", w: 1.0, pre: &["p1-7"], reward: ("curve", "rose"), spec: "4.1", old: &["bin"], notes: &[
    r"Row $n$ of Pascal’s triangle gives the coefficients of $(a+b)^n$.",
    r"$\binom{n}{r}=\frac{n!}{r!(n-r)!}$, the number of ways of choosing $r$ from $n$.",
    r"$(a+b)^n=a^n+\binom{n}{1}a^{n-1}b+\binom{n}{2}a^{n-2}b^2+\ldots+b^n$ for a positive integer $n$.",
    r"Put brackets round the whole second term: $(3x)^2=9x^2$, not $3x^2$.",
    r"To approximate a power, choose $x$ so that the bracket becomes the number you want, then substitute."],
  secs: &[("Pascal’s triangle", &["bin-pas"]), ("Factorial notation", &["bin-fact"]), ("The binomial expansion", &["bin-exp"]), ("Solving binomial problems", &["bin-coef", "bin-unk"]), ("Binomial estimation", &["bin-exp"])] },
Ch { id: "p1-9", name: "Trigonometric ratios", s: "pure", w: 1.0, pre: &["p1-4"], reward: ("title", "Triangulator"), spec: "5.1 5.3", old: &["tri"], notes: &[
    r"Cosine rule: $a^2=b^2+c^2-2bc\cos A$. Use it with three sides, or two sides and the angle between them.",
    r"Sine rule: $\frac{a}{\sin A}=\frac{b}{\sin B}$. Use it with a side and its opposite angle.",
    r"Finding an angle with the sine rule can give two answers, $\theta$ and $180°-\theta$: the ambiguous case.",
    r"Area of a triangle: $\frac{1}{2}ab\sin C$, where $C$ is between $a$ and $b$.",
    r"$\sin$ and $\cos$ repeat every $360°$; $\tan$ repeats every $180°$ and has asymptotes at $\pm 90°,\,\pm 270°,\ldots$"],
  secs: &[("The cosine rule", &["tri-cos"]), ("The sine rule", &["tri-sine", "tri-amb"]), ("Areas of triangles", &["tri-area", "tri-cos"]), ("Solving triangle problems", &["tri-prob"]), ("Graphs of sine, cosine and tangent", &["tri-graph"]), ("Transforming trigonometric graphs", &["tri-trans"])] },
Ch { id: "p1-10", name: "Trigonometric identities and equations", s: "pure", w: 2.0, pre: &["p1-9"], reward: ("curve", "wave"), spec: "5.3 5.5 5.7", old: &["tri"], notes: &[
    r"Identities: $\sin^2\theta+\cos^2\theta\equiv 1$ and $\tan\theta\equiv\frac{\sin\theta}{\cos\theta}$.",
    r"Second solutions: $\sin$: $180°-\theta$; $\cos$: $360°-\theta$; $\tan$: $\theta+180°$.",
    r"Exact values: $\sin 30°=\frac{1}{2}$, $\sin 45°=\frac{\sqrt{2}}{2}$, $\sin 60°=\frac{\sqrt{3}}{2}$, and $\cos\theta=\sin(90°-\theta)$.",
    r"For $\sin(2x+30°)$, change the interval first, find every value of the bracket, then solve for $x$.",
    r"Never divide by $\sin x$ or $\cos x$: factorise, or you lose solutions.",
    r"If an equation mixes $\sin^2x$ and $\cos x$, use the identity to write it all in one function."],
  secs: &[("Angles in all four quadrants", &["trg-quad"]), ("Exact values of trigonometrical ratios", &["trg-exact"]), ("Trigonometric identities", &["trg-prove"]), ("Simple trigonometric equations", &["trg-simple"]), ("Harder trigonometric equations", &["tri-eq"]), ("Equations and identities", &["tri-quad", "tri-factor"])] },
Ch { id: "p1-11", name: "Vectors", s: "pure", w: 1.0, pre: &["p1-5"], reward: ("title", "Vector Navigator"), spec: "10.1 10.2 10.3 10.4 10.5", old: &["vec"], notes: &[
    r"Magnitude $|a\mathbf{i}+b\mathbf{j}|=\sqrt{a^2+b^2}$. Unit vector: divide by the magnitude.",
    r"$\overrightarrow{AB}=\mathbf{b}-\mathbf{a}$: finish minus start.",
    r"Parallel vectors are scalar multiples of each other.",
    r"To show points are collinear: parallel vectors <b>and</b> a shared point.",
    r"If a point divides $AB$ in the ratio $\lambda:\mu$, its position vector is $\mathbf{a}+\frac{\lambda}{\lambda+\mu}(\mathbf{b}-\mathbf{a})$.",
    r"Speed is the magnitude of velocity. Draw a diagram before finding a bearing."],
  secs: &[("Vectors", &["vec-geo", "vec-ratio"]), ("Representing vectors", &["vec-par"]), ("Magnitude and direction", &["vec-unit", "vec-ab"]), ("Position vectors", &["vec-ab"]), ("Solving geometric problems", &["vec-ratio", "vec-geo"]), ("Modelling with vectors", &["vec-bear"])] },
Ch { id: "p1-12", name: "Differentiation", s: "pure", w: 3.0, pre: &["p1-4", "p1-7"], reward: ("theme", "chalkboard"), spec: "7.1 7.2 7.3", old: &["dif"], notes: &[
    r"First principles: $f'(x)=\lim_{h\to 0}\frac{f(x+h)-f(x)}{h}$.",
    r"$y=ax^n\Rightarrow\frac{dy}{dx}=anx^{n-1}$. Rewrite roots and fractions as powers first.",
    r"The tangent’s gradient is $\frac{dy}{dx}$ at the point; the normal’s is its negative reciprocal.",
    r"Increasing means $\frac{dy}{dx}\ge 0$; decreasing means $\frac{dy}{dx}\le 0$.",
    r"Stationary points: solve $\frac{dy}{dx}=0$. Then $\frac{d^2y}{dx^2}>0$ means minimum and $<0$ means maximum.",
    r"Optimisation: write the quantity in terms of one variable, differentiate, set to zero, and check it is a maximum or minimum."],
  secs: &[("Gradients of curves", &["dif-chord"]), ("Finding the derivative", &["dif-first"]), ("Differentiating xⁿ", &["dif-pow"]), ("Differentiating quadratics", &["dif-quad"]), ("Differentiating functions with two or more terms", &["dif-poly"]), ("Gradients, tangents and normals", &["dif-tan"]), ("Increasing and decreasing functions", &["dif-inc", "dif-stat"]), ("Second order derivatives", &["dif-sec"]), ("Stationary points", &["dif-stat"]), ("Sketching gradient functions", &["dif-sketch"]), ("Modelling with differentiation", &["dif-opt"])] },
Ch { id: "p1-13", name: "Integration", s: "pure", w: 3.0, pre: &["p1-12"], reward: ("curve", "heart"), spec: "8.1 8.2 8.3", old: &["int"], notes: &[
    r"$\int x^n\,dx=\frac{x^{n+1}}{n+1}+c$ for $n\ne -1$. Always include $+c$ on indefinite integrals.",
    r"Expand brackets and split fractions into separate powers of $x$ before integrating.",
    r"Use a given point to find $c$.",
    r"Area under a curve: $\int_a^b y\,dx$, the integral at $b$ minus the integral at $a$.",
    r"Area below the $x$-axis comes out negative, so split the integral where the curve crosses the axis.",
    r"Area between a curve and a line: integrate (top $-$ bottom) between the intersections."],
  secs: &[("Integrating xⁿ", &["int-pow"]), ("Indefinite integrals", &["int-indef"]), ("Finding functions", &["int-curve"]), ("Definite integrals", &["int-ev", "int-def"]), ("Areas under curves", &["int-under"]), ("Areas under the x-axis", &["int-below"]), ("Areas between curves and lines", &["int-area"])] },
Ch { id: "p1-14", name: "Exponentials and logarithms", s: "pure", w: 2.0, pre: &["p1-4"], reward: ("title", "Log Whisperer"), spec: "6.1 6.2 6.3 6.4 6.5 6.6 6.7", old: &["exp"], notes: &[
    r"The gradient of $y=e^{kx}$ is $ke^{kx}$, so the rate of change is proportional to $y$.",
    r"$a^x=n\iff x=\log_a n$. $\ln x$ is the inverse of $e^x$.",
    r"$\log a+\log b=\log ab$, $\log a-\log b=\log\frac{a}{b}$, $k\log a=\log a^k$.",
    r"You cannot take the log of a negative number: check the solutions of log equations.",
    r"Linear form: $y=ax^n$ gives $\log y=n\log x+\log a$; $y=ab^x$ gives $\log y=x\log b+\log a$.",
    r"In $P=Ae^{kt}$, $A$ is the value when $t=0$. Comment on what happens as $t$ becomes large."],
  secs: &[("Exponential functions", &["exp-graph"]), ("y = eˣ", &["exp-diff"]), ("Exponential modelling", &["exp-model"]), ("Logarithms", &["log-def"]), ("Laws of logarithms", &["log-laws", "exp-law"]), ("Solving equations using logarithms", &["exp-solve"]), ("Working with natural logarithms", &["log-ln", "exp-quad"]), ("Logarithms and non-linear data", &["exp-lin"])] },
// ================================================================ Statistics and Mechanics Year 1
Ch { id: "s1-1", name: "Data collection", s: "stats", w: 0.8, pre: &[], reward: ("title", "Sampler"), spec: "1.1", old: &["dat"], notes: &[
    r"A census asks everyone; a sample asks some. Samples are quicker and cheaper but may not represent the population.",
    r"Simple random: every member is equally likely to be chosen. Systematic: every $k$th member from a random start.",
    r"Stratified: $\frac{\text{number in stratum}}{\text{number in population}}\times$ sample size from each group, chosen at random.",
    r"Quota and opportunity samples need no sampling frame, but they are not random and can be biased.",
    r"Discrete data takes only certain values; continuous data can take any value in a range.",
    r"Large data set: May to October, 1987 and 2015. “tr” means less than 0.05 mm of rain, cloud cover is in oktas, windspeed in knots."],
  secs: &[("Populations and samples", &["smp-pop"]), ("Sampling", &["dat-samp", "smp-sys"]), ("Non-random sampling", &["smp-non"]), ("Types of data", &["smp-type"]), ("The large data set", &["lds-calc", "dat-lds"])] },
Ch { id: "s1-2", name: "Measures of location and spread", s: "stats", w: 1.2, pre: &["s1-1"], reward: ("title", "Data Wrangler"), spec: "2.3", old: &["dat"], notes: &[
    r"Mean $\bar{x}=\frac{\sum x}{n}$, or $\frac{\sum fx}{\sum f}$ from a table. For grouped data use the mid-points: it is an estimate.",
    r"Variance $\sigma^2=\frac{\sum x^2}{n}-\bar{x}^2$: “mean of the squares minus square of the mean”. Standard deviation is its square root.",
    r"Interpolation: lower boundary $+\frac{\text{places into the class}}{\text{class frequency}}\times$ class width.",
    r"Interquartile range $Q_3-Q_1$ and the interpercentile range ignore extreme values.",
    r"Coding $y=\frac{x-a}{b}$: $\bar{y}=\frac{\bar{x}-a}{b}$ and $\sigma_y=\frac{\sigma_x}{b}$ (the shift does not affect spread)."],
  secs: &[("Measures of central tendency", &["loc-cen", "dat-grp"]), ("Other measures of location", &["dat-int", "loc-pct"]), ("Measures of spread", &["spr-ipr"]), ("Variance and standard deviation", &["dat-sum", "dat-grp"]), ("Coding", &["spr-code", "dat-sum"])] },
Ch { id: "s1-3", name: "Representations of data", s: "stats", w: 1.0, pre: &["s1-2"], reward: ("curve", "cardioid"), spec: "2.1 2.4", old: &["dat"], notes: &[
    r"A common outlier rule: below $Q_1-1.5\times$ IQR or above $Q_3+1.5\times$ IQR. Use whichever rule the question gives.",
    r"Remove an outlier only if it is clearly an error: this is cleaning the data.",
    r"Box plots show the quartiles and the range, with outliers marked separately.",
    r"In a histogram, <b>area</b> is proportional to frequency: frequency density $=\frac{\text{frequency}}{\text{class width}}$.",
    r"Compare two data sets with one measure of location and one of spread, <b>in context</b>.",
    r"Use the median with the interquartile range, or the mean with the standard deviation: do not mix them."],
  secs: &[("Outliers", &["dat-box", "out-sd"]), ("Box plots", &["rep-box"]), ("Cumulative frequency", &["rep-cum"]), ("Histograms", &["dat-hist", "rep-hist"]), ("Comparing data", &["rep-cmp"])] },
Ch { id: "s1-4", name: "Correlation", s: "stats", w: 0.7, pre: &["s1-2"], reward: ("title", "Line of Best Fit"), spec: "2.2", old: &["dat"], notes: &[
    r"Describe correlation as positive, negative or none, and then say what it means in context.",
    r"Correlation does not imply causation.",
    r"For the regression line of $y$ on $x$, $y=a+bx$: $b$ is the average change in $y$ for each extra 1 of $x$.",
    r"Only use it to estimate $y$ from $x$, and only within the range of the data (interpolation). Extrapolation is unreliable."],
  secs: &[("Correlation", &["cor-scat"]), ("Linear regression", &["dat-reg", "cor-line"])] },
Ch { id: "s1-5", name: "Probability", s: "stats", w: 1.2, pre: &["s1-1"], reward: ("curve", "star"), spec: "3.1", old: &["prb"], notes: &[
    r"List or draw the sample space when outcomes are equally likely.",
    r"$P(A\text{ or }B)=P(A)+P(B)-P(A\text{ and }B)$. A Venn diagram shows why.",
    r"Mutually exclusive: $P(A\text{ and }B)=0$, so the circles do not overlap.",
    r"Independent: $P(A\text{ and }B)=P(A)\times P(B)$. Test this with numbers when asked to show it.",
    r"On a tree diagram, multiply along the branches and add between paths. Without replacement, the second set of branches changes."],
  secs: &[("Calculating probabilities", &["prb-calc"]), ("Venn diagrams", &["prb-venn", "prb-three"]), ("Mutually exclusive and independent events", &["prb-ind", "prb-venn"]), ("Tree diagrams", &["prb-tree"])] },
Ch { id: "s1-6", name: "Statistical distributions", s: "stats", w: 1.4, pre: &["s1-5"], reward: ("curve", "bell"), spec: "4.1", old: &["prb"], notes: &[
    r"The probabilities in a distribution add up to 1. Use this to find an unknown constant.",
    r"$X\sim B(n,\,p)$: $P(X=r)=\binom{n}{r}p^r(1-p)^{n-r}$.",
    r"Conditions: a fixed number of trials, two outcomes, constant probability, independent trials.",
    r"$P(X\ge k)=1-P(X\le k-1)$ and $P(X<k)=P(X\le k-1)$. Write it out before touching the calculator."],
  secs: &[("Probability distributions", &["prb-dist", "prb-uni"]), ("The binomial distribution", &["prb-bin"]), ("Cumulative probabilities", &["bin-cum", "prb-bin"])] },
Ch { id: "s1-7", name: "Hypothesis testing", s: "stats", w: 2.0, pre: &["s1-6"], reward: ("mode", "gauntlet"), spec: "5.1 5.2", old: &["hyp"], notes: &[
    r"State $H_0$ and $H_1$ in terms of the parameter $p$. One-tailed for a direction, two-tailed for “changed”.",
    r"Find the probability of a result <b>at least as extreme</b> as the one observed, assuming $H_0$.",
    r"Less than the significance level: reject $H_0$. For two tails, compare with half the level.",
    r"The critical region is the set of values that would lead you to reject $H_0$. The actual significance level is the probability of landing in it.",
    r"Conclude in context and without certainty: “there is sufficient evidence to suggest…”."],
  secs: &[("Hypothesis testing", &["hyp-lang", "hyp-one"]), ("Finding critical values", &["hyp-crit", "hyp-cr"]), ("One-tailed tests", &["hyp-one"]), ("Two-tailed tests", &["hyp-two", "hyp-cr"])] },
Ch { id: "s1-8", name: "Modelling in mechanics", s: "mech", w: 0.6, pre: &[], reward: ("title", "Model Student"), spec: "6.1", old: &["kin"], notes: &[
    r"Particle: the mass acts at a point, and you can ignore rotation and air resistance.",
    r"Light: no mass, so the tension is the same all along the string. Inextensible: connected objects share the same acceleration.",
    r"Smooth: no friction. Uniform: the weight acts at the mid-point. Rigid: does not bend.",
    r"Convert to metres, kilograms and seconds first. To change km h⁻¹ to m s⁻¹, divide by 3.6.",
    r"Vectors have direction: displacement, velocity, acceleration, force, weight. Scalars do not: distance, speed, time, mass."],
  secs: &[("Constructing a model", &["mod-con"]), ("Modelling assumptions", &["mod-ass"]), ("Quantities and units", &["mod-unit"]), ("Working with vectors", &["mod-vec"])] },
Ch { id: "s1-9", name: "Constant acceleration", s: "mech", w: 2.0, pre: &["s1-8", "p1-2"], reward: ("title", "SUVAT Pilot"), spec: "7.1 7.2 7.3", old: &["kin"], notes: &[
    r"Displacement–time graph: the gradient is velocity. Velocity–time graph: the gradient is acceleration and the area is displacement.",
    r"$v=u+at$, $\; s=\frac{1}{2}(u+v)t$, $\; v^2=u^2+2as$, $\; s=ut+\frac{1}{2}at^2$, $\; s=vt-\frac{1}{2}at^2$.",
    r"List $s,\,u,\,v,\,a,\,t$, fill in what you know, and choose the formula without the one you neither know nor want.",
    r"Choose a positive direction and stick to it. Moving freely under gravity with up as positive: $a=-9.8$.",
    r"At the highest point the velocity is zero, but the acceleration is still $g$ downwards."],
  secs: &[("Displacement–time graphs", &["kin-st"]), ("Velocity–time graphs", &["kin-vt"]), ("Constant acceleration formulae 1", &["kin-suvat", "kin-conv"]), ("Constant acceleration formulae 2", &["kin-suv2"]), ("Vertical motion under gravity", &["kin-throw"])] },
Ch { id: "s1-10", name: "Forces and motion", s: "mech", w: 2.2, pre: &["s1-9"], reward: ("theme", "night"), spec: "8.1 8.2 8.3 8.4", old: &["frc"], notes: &[
    r"Resultant force $F=ma$. Weight $W=mg$, with $g=9.8\text{ m s}^{-2}$ unless told otherwise.",
    r"At rest or at constant velocity, the resultant force is zero.",
    r"Connected particles: write one equation for each, or treat them as one when you do not need the tension.",
    r"Over a smooth pulley, the heavier particle has $Mg-T=Ma$ and the lighter one $T-mg=ma$.",
    r"Newton’s third law: the forces two objects exert on each other are equal and opposite.",
    r"With $g=9.8$, give answers to 2 or 3 significant figures."],
  secs: &[("Force diagrams", &["frc-diag"]), ("Forces as vectors", &["frc-ij"]), ("Forces and acceleration", &["frc-lift", "frc-acc"]), ("Motion in 2 dimensions", &["frc-vec"]), ("Connected particles", &["frc-tow"]), ("Pulleys", &["frc-pulley"])] },
Ch { id: "s1-11", name: "Variable acceleration", s: "mech", w: 1.4, pre: &["s1-9", "p1-13"], reward: ("title", "Rate Master"), spec: "7.4", old: &["kin"], notes: &[
    r"$v=\frac{ds}{dt}$ and $a=\frac{dv}{dt}=\frac{d^2s}{dt^2}$.",
    r"Go back by integrating: $v=\int a\,dt$ and $s=\int v\,dt$. Use the starting values to find each constant.",
    r"The greatest or least velocity is where $a=0$. The greatest displacement is where $v=0$.",
    r"Distance is not displacement if the particle changes direction: split the integral where $v=0$.",
    r"The constant acceleration formulae only work when $a$ is constant. They come from integrating $a$."],
  secs: &[("Functions of time", &["kin-fun"]), ("Using differentiation", &["kin-var"]), ("Maxima and minima problems", &["kin-max"]), ("Using integration", &["kin-int", "kin-var"]), ("Constant acceleration formulae", &["kin-ca"])] },
// ================================================================ Pure Mathematics Year 2
Ch { id: "p2-1", name: "Algebraic methods", s: "pure", w: 1.5, pre: &["p1-7"], reward: ("title", "Contradictor"), spec: "1.1 2.6 2.10", old: &["par"], notes: &[
    r"Contradiction: assume the opposite, reason to something impossible, and conclude the original statement is true.",
    r"$\frac{\ldots}{(x-a)(x-b)}=\frac{A}{x-a}+\frac{B}{x-b}$. Substitute the roots to find $A$ and $B$.",
    r"A repeated factor needs two terms: $\frac{A}{x-a}+\frac{B}{(x-a)^2}$.",
    r"If the top has degree equal to or higher than the bottom, the fraction is improper: divide first.",
    r"To add fractions, use the product of the factors as a common denominator, without repeating shared factors."],
  secs: &[("Proof by contradiction", &["par-contra"]), ("Algebraic fractions", &["afr-mul", "afr-add"]), ("Partial fractions", &["par-two"]), ("Repeated factors", &["par-rep"]), ("Algebraic division", &["afr-div", "par-imp"])] },
Ch { id: "p2-2", name: "Functions and graphs", s: "pure", w: 2.0, pre: &["p1-4"], reward: ("title", "Function Composer"), spec: "2.7 2.8 2.9", old: &["fun"], notes: &[
    r"$fg(x)$ means $g$ first, then $f$.",
    r"For the inverse: write $y=f(x)$, rearrange for $x$, swap letters. The domain of $f^{-1}$ is the range of $f$.",
    r"Only one-to-one functions have an inverse. Its graph is the reflection in $y=x$.",
    r"$|f(x)|=k$ gives two equations: $f(x)=k$ and $f(x)=-k$. Check each solution when the other side contains $x$.",
    r"$y=|f(x)|$ reflects the negative parts up; $y=f(|x|)$ mirrors the right-hand side in the $y$-axis."],
  secs: &[("The modulus function", &["mod-graph", "fun-mod"]), ("Functions and mappings", &["fun-map"]), ("Composite functions", &["fun-comp"]), ("Inverse functions", &["fun-inv"]), ("y = |f(x)| and y = f(|x|)", &["mod-sk"]), ("Combining transformations", &["fun-trans"]), ("Solving modulus problems", &["mod-k", "fun-modineq"])] },
Ch { id: "p2-3", name: "Sequences and series", s: "pure", w: 2.0, pre: &["p1-14"], reward: ("theme", "highlighter"), spec: "4.2 4.3 4.4 4.5 4.6", old: &["seq"], notes: &[
    r"Arithmetic: $u_n=a+(n-1)d$, $S_n=\frac{n}{2}\left(2a+(n-1)d\right)$.",
    r"Geometric: $u_n=ar^{n-1}$, $S_n=\frac{a(1-r^n)}{1-r}$, and $S_\infty=\frac{a}{1-r}$ for $|r|<1$.",
    r"For “the least number of terms”, set up an inequality and use logs. Dividing by $\log r$ with $r<1$ reverses it.",
    r"For $\sum$ notation, write out the first few terms to see what kind of series it is.",
    r"Periodic sequences repeat: find the order, then split the sum into full cycles plus a remainder."],
  secs: &[("Arithmetic sequences", &["seq-nth"]), ("Arithmetic series", &["seq-ar", "seq-proof"]), ("Geometric sequences", &["geo-nth"]), ("Geometric series", &["geo-sum"]), ("Sum to infinity", &["seq-geo"]), ("Sigma notation", &["seq-sig", "sig-geo"]), ("Recurrence relations", &["seq-rec"]), ("Modelling with series", &["seq-save"])] },
Ch { id: "p2-4", name: "Binomial expansion", s: "pure", w: 1.0, pre: &["p1-8", "p2-1"], reward: ("curve", "spiral"), spec: "4.1", old: &["bi2"], notes: &[
    r"$(1+x)^n=1+nx+\frac{n(n-1)}{2!}x^2+\frac{n(n-1)(n-2)}{3!}x^3+\ldots$ for $|x|<1$ and any rational $n$.",
    r"The first term must be 1: $(a+bx)^n=a^n\left(1+\frac{b}{a}x\right)^n$.",
    r"Valid when $\left|\frac{b}{a}x\right|<1$. For a combination, take the stricter condition.",
    r"Split a complicated fraction into partial fractions, then expand each one."],
  secs: &[("Expanding (1 + x)ⁿ", &["bi2-recip"]), ("Expanding (a + bx)ⁿ", &["bi2-exp", "bi2-unk"]), ("Using partial fractions", &["bi2-pf"])] },
Ch { id: "p2-5", name: "Radians", s: "pure", w: 1.2, pre: &["p1-10"], reward: ("title", "Radian Native"), spec: "5.1 5.2 5.7", old: &["rad"], notes: &[
    r"$\pi$ radians $=180°$.",
    r"Arc length $l=r\theta$ and sector area $\frac{1}{2}r^2\theta$, with $\theta$ in radians.",
    r"Segment area $\frac{1}{2}r^2(\theta-\sin\theta)$.",
    r"Small angles: $\sin\theta\approx\theta$, $\tan\theta\approx\theta$, $\cos\theta\approx 1-\frac{\theta^2}{2}$.",
    r"Check whether the interval is in degrees or radians, and set your calculator to match."],
  secs: &[("Radian measure", &["rad-conv"]), ("Arc length", &["rad-arc", "rad-sec"]), ("Areas of sectors and segments", &["rad-sec", "rad-per"]), ("Solving trigonometric equations", &["rad-eq"]), ("Small angle approximations", &["rad-small"])] },
Ch { id: "p2-6", name: "Trigonometric functions", s: "pure", w: 1.5, pre: &["p2-5"], reward: ("title", "Secant Agent"), spec: "5.3 5.4 5.5", old: &["tr2"], notes: &[
    r"$\sec\theta=\frac{1}{\cos\theta}$, $\cosec\theta=\frac{1}{\sin\theta}$, $\cot\theta=\frac{1}{\tan\theta}=\frac{\cos\theta}{\sin\theta}$.",
    r"$\sec$ and $\cosec$ never take values between $-1$ and $1$, and have asymptotes where $\cos$ or $\sin$ is zero.",
    r"$\sec^2\theta\equiv 1+\tan^2\theta$ and $\cosec^2\theta\equiv 1+\cot^2\theta$.",
    r"$\arcsin x$ and $\arctan x$ give values from $-\frac{\pi}{2}$ to $\frac{\pi}{2}$; $\arccos x$ gives values from $0$ to $\pi$."],
  secs: &[("Secant, cosecant and cotangent", &["sec-val"]), ("Graphs of sec x, cosec x and cot x", &["sec-graph"]), ("Using sec x, cosec x and cot x", &["sec-eq"]), ("Trigonometric identities", &["tr2-sec"]), ("Inverse trigonometric functions", &["tr2-arc"])] },
Ch { id: "p2-7", name: "Trigonometry and modelling", s: "pure", w: 2.5, pre: &["p2-6"], reward: ("curve", "lissajous"), spec: "5.6 5.7 5.8 5.9", old: &["tr2"], notes: &[
    r"$\sin(A\pm B)\equiv\sin A\cos B\pm\cos A\sin B$ and $\cos(A\pm B)\equiv\cos A\cos B\mp\sin A\sin B$.",
    r"$\sin 2A\equiv 2\sin A\cos A$ and $\cos 2A\equiv\cos^2A-\sin^2A\equiv 2\cos^2A-1\equiv 1-2\sin^2A$.",
    r"$a\sin\theta+b\cos\theta\equiv R\sin(\theta+\alpha)$ with $R=\sqrt{a^2+b^2}$ and $\tan\alpha=\frac{b}{a}$. Its maximum is $R$.",
    r"In a proof, start from one side and work to the other.",
    r"In a model, the greatest and least values come from $\sin$ or $\cos$ being $\pm 1$."],
  secs: &[("Addition formulae", &["add-ex"]), ("Using the angle addition formulae", &["tr2-add"]), ("Double-angle formulae", &["dbl-val"]), ("Solving trigonometric equations", &["tr2-dbl"]), ("Simplifying a cos x ± b sin x", &["tr2-R"]), ("Proving trigonometric identities", &["tr2-proof"]), ("Modelling with trigonometric functions", &["trg-mod"])] },
Ch { id: "p2-8", name: "Parametric equations", s: "pure", w: 1.8, pre: &["p2-7"], reward: ("curve", "butterfly"), spec: "3.3 3.4", old: &["prm"], notes: &[
    r"Eliminate $t$ by rearranging one equation, or with $\sin^2t+\cos^2t\equiv 1$.",
    r"The domain of the Cartesian equation is the range of $x(t)$; its range is the range of $y(t)$.",
    r"To find where a curve meets a line, substitute both parametric equations into the line and solve for $t$.",
    r"In modelling, $t$ is usually time: check which values of $t$ make sense."],
  secs: &[("Parametric equations", &["prm-dom"]), ("Using trigonometric identities", &["prm-cart"]), ("Curve sketching", &["prm-sk"]), ("Points of intersection", &["prm-int"]), ("Modelling with parametric equations", &["prm-mod"])] },
Ch { id: "p2-9", name: "Differentiation", s: "pure", w: 3.0, pre: &["p1-12", "p1-14", "p2-7"], reward: ("theme", "lcd"), spec: "7.1 7.2 7.3 7.4 7.5", old: &["df2"], notes: &[
    r"$\sin kx\to k\cos kx$, $\cos kx\to -k\sin kx$, $\tan kx\to k\sec^2kx$, $\ln x\to\frac{1}{x}$, $a^x\to a^x\ln a$.",
    r"Chain rule: $\frac{dy}{dx}=\frac{dy}{du}\times\frac{du}{dx}$.",
    r"Product: $(uv)'=uv'+vu'$. Quotient: $\left(\frac{u}{v}\right)'=\frac{vu'-uv'}{v^2}$.",
    r"Parametric: $\frac{dy}{dx}=\frac{dy}{dt}\div\frac{dx}{dt}$.",
    r"Implicit: differentiate $y$ terms and multiply by $\frac{dy}{dx}$; $xy\to x\frac{dy}{dx}+y$.",
    r"Convex: $\frac{d^2y}{dx^2}\ge 0$. Point of inflection: $\frac{d^2y}{dx^2}$ changes sign. Connected rates use the chain rule."],
  secs: &[("Differentiating sin x and cos x", &["df9-sin", "df2-first"]), ("Differentiating exponentials and logarithms", &["df2-ax"]), ("The chain rule", &["df2-chain"]), ("The product rule", &["df2-prod"]), ("The quotient rule", &["df2-quot"]), ("Differentiating trigonometric functions", &["df9-trig"]), ("Parametric differentiation", &["prm-tan", "prm-trig"]), ("Implicit differentiation", &["df2-imp"]), ("Using second derivatives", &["df2-inflex"]), ("Rates of change", &["df2-rate"])] },
Ch { id: "p2-10", name: "Numerical methods", s: "pure", w: 1.8, pre: &["p2-9"], reward: ("curve", "damped"), spec: "9.1 9.2 9.3 9.5", old: &["num"], notes: &[
    r"A sign change of a <b>continuous</b> function on an interval means there is a root in it.",
    r"To show a root is correct to a given accuracy, test the function at the upper and lower bounds.",
    r"Iteration $x_{n+1}=g(x_n)$ converges near a root if $|g'(x)|<1$. Show it with a staircase or cobweb diagram.",
    r"Newton–Raphson: $x_{n+1}=x_n-\frac{f(x_n)}{f'(x_n)}$. It fails at or near a stationary point."],
  secs: &[("Locating roots", &["num-root", "num-fail"]), ("Iteration", &["num-iter"]), ("The Newton–Raphson method", &["num-newton"]), ("Applications to modelling", &["num-mod"])] },
Ch { id: "p2-11", name: "Integration", s: "pure", w: 4.0, pre: &["p1-13", "p2-1", "p2-9"], reward: ("title", "Integrator"), spec: "7.6 8.2 8.3 8.4 8.5 8.6 8.7 8.8 9.4", old: &["in2", "deq"], notes: &[
    r"$\int f(ax+b)\,dx$: integrate as usual and divide by $a$. $\int\frac{f'(x)}{f(x)}\,dx=\ln|f(x)|+c$.",
    r"$\sin^2x$ and $\cos^2x$: use the $\cos 2x$ identities first.",
    r"Substitution: replace $dx$ and change the limits. By parts: $\int u\frac{dv}{dx}\,dx=uv-\int v\frac{du}{dx}\,dx$. For $\ln x$, take $u=\ln x$.",
    r"Split rational functions into partial fractions before integrating.",
    r"Parametric area: $\int y\,\frac{dx}{dt}\,dt$, changing the limits to $t$.",
    r"Trapezium rule: $\frac{h}{2}\left(y_0+y_n+2(y_1+\ldots+y_{n-1})\right)$. It over-estimates where the curve is convex.",
    r"Differential equations: separate the variables, integrate both sides with one constant, then use the initial condition to find it."],
  secs: &[("Integrating standard functions", &["int-std"]), ("Integrating f(ax + b)", &["int-lin"]), ("Using trigonometric identities", &["in2-trig"]), ("Reverse chain rule", &["in2-rev"]), ("Integration by substitution", &["in2-sub"]), ("Integration by parts", &["in2-parts", "in2-log"]), ("Partial fractions", &["in2-pf"]), ("Finding areas", &["in2-btw", "prm-area", "in2-sum"]), ("The trapezium rule", &["num-trap"]), ("Solving differential equations", &["deq-sep"]), ("Modelling with differential equations", &["deq-cool", "deq-tank", "deq-log"])] },
Ch { id: "p2-12", name: "Vectors", s: "pure", w: 1.2, pre: &["p1-11"], reward: ("title", "Third Dimension"), spec: "10.1 10.2 10.3 10.4 10.5", old: &["ve3"], notes: &[
    r"$|a\mathbf{i}+b\mathbf{j}+c\mathbf{k}|=\sqrt{a^2+b^2+c^2}$.",
    r"Distance between points: the magnitude of $\mathbf{b}-\mathbf{a}$.",
    r"The angle $\mathbf{a}$ makes with the $x$-axis has $\cos\theta=\frac{a_1}{|\mathbf{a}|}$, and similarly for $y$ and $z$.",
    r"For an angle in a triangle, find the three side lengths and use the cosine rule.",
    r"In parallelogram $ABCD$: $\overrightarrow{AB}=\overrightarrow{DC}$."],
  secs: &[("3D coordinates", &["ve3-dist"]), ("Vectors in 3D", &["ve3-unit", "ve3-ang"]), ("Solving geometric problems", &["ve3-para", "ve3-ang"]), ("Application to mechanics", &["ve3-mech"])] },
// ================================================================ Statistics and Mechanics Year 2
Ch { id: "s2-1", name: "Regression, correlation and hypothesis testing", s: "stats", w: 1.2, pre: &["s1-4", "s1-7", "p1-14"], reward: ("title", "Correlation Cautious"), spec: "2.2 5.1", old: &["reg"], notes: &[
    r"Non-linear models: $\log y$ against $\log x$ is linear for $y=ax^n$; $\log y$ against $x$ is linear for $y=kb^x$.",
    r"The product moment correlation coefficient $r$ measures <b>linear</b> correlation: $-1\le r\le 1$.",
    r"Test $H_0:\rho=0$ against $\rho>0$, $\rho<0$ or $\rho\ne 0$. If $|r|$ is beyond the critical value, reject $H_0$.",
    r"For a two-tailed test, halve the significance level before using the table."],
  secs: &[("Exponential models", &["reg-log", "reg-exp"]), ("Measuring correlation", &["reg-pmcc"]), ("Hypothesis testing for zero correlation", &["reg-line", "reg-pmcc"])] },
Ch { id: "s2-2", name: "Conditional probability", s: "stats", w: 1.2, pre: &["s1-5"], reward: ("title", "Given That"), spec: "3.1 3.2", old: &["cpr"], notes: &[
    r"$A\cap B$ is “both”, $A\cup B$ is “either or both”, and $A'$ is “not $A$”.",
    r"$P(A\,|\,B)=\frac{P(A\cap B)}{P(B)}$: the condition becomes the new total.",
    r"$A$ and $B$ are independent exactly when $P(A\,|\,B)=P(A)$.",
    r"On a tree diagram, second-stage branches are conditional probabilities.",
    r"To go backwards through a tree: the path you want, divided by all the paths that give the condition."],
  secs: &[("Set notation", &["cpr-set"]), ("Conditional probability", &["cpr-table"]), ("Conditional probabilities in Venn diagrams", &["cpr-venn"]), ("Probability formulae", &["cpr-form", "cpr-venn"]), ("Tree diagrams", &["cpr-tree"])] },
Ch { id: "s2-3", name: "The normal distribution", s: "stats", w: 2.6, pre: &["s1-7", "s2-2"], reward: ("theme", "aurora"), spec: "4.2 4.3 5.3", old: &["nor"], notes: &[
    r"$X\sim N(\mu,\,\sigma^2)$: the second number is the <b>variance</b>.",
    r"About 68%, 95% and 99.7% of values lie within 1, 2 and 3 standard deviations. Points of inflection are at $\mu\pm\sigma$.",
    r"Standardise with $Z=\frac{X-\mu}{\sigma}$. With $\mu$ or $\sigma$ unknown, turn the probability into a $z$-value, then solve.",
    r"Approximating $B(n,\,p)$ for large $n$ and $p$ near $0.5$: $N(np,\,np(1-p))$ with a continuity correction.",
    r"Sample mean: $\bar{X}\sim N\left(\mu,\,\frac{\sigma^2}{n}\right)$. Use this in hypothesis tests about a mean."],
  secs: &[("The normal distribution", &["nor-shape"]), ("Finding probabilities", &["nor-core", "nor-prob"]), ("The inverse normal distribution function", &["nor-inv"]), ("The standard normal distribution", &["nor-z"]), ("Finding μ and σ", &["nor-unk", "nor-two"]), ("Approximating a binomial distribution", &["nor-approx"]), ("Hypothesis testing with the normal distribution", &["nor-test"])] },
Ch { id: "s2-4", name: "Moments", s: "mech", w: 1.2, pre: &["s1-10"], reward: ("title", "Perfectly Balanced"), spec: "9.1", old: &["mom"], notes: &[
    r"Moment $=$ force $\times$ <b>perpendicular</b> distance from the pivot (N m). For a force at an angle $\theta$, use $Fd\sin\theta$.",
    r"In equilibrium: clockwise moments equal anticlockwise moments about <b>any</b> point, and the forces balance.",
    r"Take moments about a point where an unknown force acts to remove it from the equation.",
    r"A uniform rod’s weight acts at its mid-point. For a non-uniform rod, let the distance to the centre of mass be $x$.",
    r"On the point of tilting about one support, the reaction at the other support is zero."],
  secs: &[("Moments", &["mom-one"]), ("Resultant moments", &["mom-res"]), ("Equilibrium", &["mom-beam"]), ("Centres of mass", &["mom-non"]), ("Tilting", &["mom-tilt"])] },
Ch { id: "s2-5", name: "Forces and friction", s: "mech", w: 1.6, pre: &["s1-10", "p1-10"], reward: ("title", "Friction Fighter"), spec: "8.5 8.6", old: &["fri"], notes: &[
    r"A force $F$ at angle $\theta$ has components $F\cos\theta$ next to the angle and $F\sin\theta$ opposite it.",
    r"On a slope at angle $\theta$: weight is $mg\sin\theta$ down the slope and $mg\cos\theta$ into it.",
    r"$F\le\mu R$, with equality when moving or about to move. Friction opposes motion.",
    r"Find $R$ by resolving perpendicular to the plane. A pull at an angle changes $R$."],
  secs: &[("Resolving forces", &["res-comp", "fri-res"]), ("Inclined planes", &["inc-smooth"]), ("Friction", &["fri-push"])] },
Ch { id: "s2-6", name: "Projectiles", s: "mech", w: 2.0, pre: &["s1-9", "p1-10"], reward: ("curve", "fountain"), spec: "7.5", old: &["prj"], notes: &[
    r"Split the initial velocity: horizontal $U\cos\theta$, vertical $U\sin\theta$.",
    r"Horizontal velocity is constant; vertical motion has acceleration $g$ downwards.",
    r"Time links the two directions. At the highest point the vertical velocity is zero.",
    r"Assumptions: a particle, no air resistance, constant $g$.",
    r"Be ready to derive the time of flight, the range and the equation of the path."],
  secs: &[("Horizontal projection", &["prj-horiz"]), ("Horizontal and vertical components", &["prj-comp"]), ("Projection at any angle", &["prj-angle", "prj-max"]), ("Projectile motion formulae", &["prj-eqn"])] },
Ch { id: "s2-7", name: "Applications of forces", s: "mech", w: 2.2, pre: &["s2-4", "s2-5"], reward: ("title", "Master of Forces"), spec: "8.2 8.4 8.5 8.6 9.1", old: &["fri", "mom"], notes: &[
    r"In equilibrium, the forces balance in <b>any</b> two perpendicular directions. Choose the directions that make the algebra easiest.",
    r"On the point of sliding up, friction acts down the plane; on the point of sliding down, it acts up the plane.",
    r"Ladders: resolve both ways and take moments about the foot. Friction at the ground balances the reaction at a smooth wall.",
    r"If a particle comes to rest on a slope, compare $mg\sin\theta$ with $\mu R$ to see whether it slides back.",
    r"Connected particles on slopes: one equation along the plane for each, with the same tension and acceleration."],
  secs: &[("Static particles", &["fri-eq"]), ("Modelling with statics", &["sta-mod"]), ("Friction and static particles", &["sta-fric"]), ("Static rigid bodies", &["mom-ladder"]), ("Dynamics and inclined planes", &["fri-slope"]), ("Connected particles", &["fri-pull"])] },
Ch { id: "s2-8", name: "Further kinematics", s: "mech", w: 1.6, pre: &["s2-6", "p2-9"], reward: ("title", "Master of Motion"), spec: "7.3 7.4 7.5", old: &["kn2"], notes: &[
    r"The constant acceleration formulae work with vectors: $\mathbf{v}=\mathbf{u}+\mathbf{a}t$ and $\mathbf{r}=\mathbf{r}_0+\mathbf{u}t+\frac{1}{2}\mathbf{a}t^2$.",
    r"For a projectile in vector form, $\mathbf{a}=-9.8\mathbf{j}$.",
    r"Differentiate or integrate each component separately; the constant of integration is a vector.",
    r"Speed is the magnitude of velocity.",
    r"Moving parallel to $\mathbf{i}$ means the $\mathbf{j}$ component of velocity is zero."],
  secs: &[("Vectors in kinematics", &["kn2-suvat"]), ("Vector methods with projectiles", &["kn2-prj"]), ("Variable acceleration in one dimension", &["kn2-var"]), ("Differentiating vectors", &["kn2-calc"]), ("Integrating vectors", &["kn2-int"])] },
];

struct Index { ch: HashMap<&'static str, usize>, tpl: HashMap<&'static str, usize>, by: Vec<Vec<&'static bank::T>> }
fn index() -> &'static Index {
    static I: OnceLock<Index> = OnceLock::new();
    I.get_or_init(|| {
        let (mut ch, mut tpl, mut by) = (HashMap::new(), HashMap::new(), vec![]);
        for (i, c) in CHAPTERS.iter().enumerate() { ch.insert(c.id, i); for (_, ts) in c.secs { for t in *ts { tpl.entry(*t).or_insert(i); } } }
        for (i, c) in CHAPTERS.iter().enumerate() { let mut v: Vec<&'static bank::T> = vec![]; for (_, ts) in c.secs { for t in *ts { if tpl[t] == i && !v.iter().any(|x| x.0 == *t) { v.push(bank::find(t).unwrap_or_else(|| panic!("no question type {t}"))); } } } by.push(v); }
        Index { ch, tpl, by }
    })
}
pub fn chapter(id: &str) -> Option<&'static Ch> { index().ch.get(id).map(|&i| &CHAPTERS[i]) }
pub fn ch(id: &str) -> &'static Ch { chapter(id).unwrap_or(&CHAPTERS[0]) }
/// The chapter a question type belongs to.
pub fn chapter_of(tpl: &str) -> &'static Ch { &CHAPTERS[index().tpl.get(tpl).copied().unwrap_or(0)] }
/// The question types whose home is this chapter.
pub fn types_in(id: &str) -> &'static [&'static bank::T] { index().ch.get(id).map_or(&[], |&i| &index().by[i]) }
/// Number (from 1) and name of the section that practises a question type within a chapter.
pub fn section_of(c: &Ch, tpl: &str) -> (usize, &'static str) { c.secs.iter().position(|s| s.1.contains(&tpl)).map_or((0, ""), |i| (i + 1, c.secs[i].0)) }
/// Does chapter a depend, at any depth, on chapter b?
pub fn needs(a: &str, b: &str) -> bool { ch(a).pre.iter().any(|p| *p == b || needs(p, b)) }

pub const MODES: [(&str, &str, &str); 3] = [("clinic", "Error clinic", "Fresh versions of the question types you got wrong."), ("sprint", "Sprint", "Three minutes of quick questions. Beat your best score."), ("gauntlet", "Gauntlet", "Three lives, and exam questions that keep getting harder.")];
pub const THEMES: [(&str, &str); 7] = [("paper", "Graph paper"), ("blueprint", "Blueprint"), ("chalkboard", "Chalkboard"), ("night", "Night shift"), ("highlighter", "Highlighter"), ("lcd", "Old calculator"), ("aurora", "Aurora")];
/// Calculator gallery: id, name, rows, parameter range.
pub const CURVES: [(&str, &str, &[&str], [f64; 2]); 11] = [
    ("rose", "Seven-petal rose", &["(6cos(7t)cos(t), 6cos(7t)sin(t))"], TURN), ("wave", "Beating wave", &["y = 3sin(5x)cos(x/2)"], TURN), ("heart", "Heart", &["(x^2+y^2-9)^3 = 9x^2y^3/1.2"], TURN),
    ("cardioid", "Cardioid", &["(3cos(t)(1-cos(t))+2, 3sin(t)(1-cos(t)))"], TURN), ("star", "Five-point star", &["(4cos(2t)+2cos(3t), 4sin(2t)-2sin(3t))"], TURN),
    ("bell", "Bell curve", &["y = 5e^(-x^2/2)", "y = -5xe^(-x^2/2)"], TURN), ("spiral", "Growth spiral", &["(0.2e^(0.15t)cos(t), 0.2e^(0.15t)sin(t))"], [0.0, 24.0]), ("lissajous", "Lissajous knot", &["(6sin(3t), 5sin(4t))"], TURN),
    ("butterfly", "Butterfly", &["(2sin(t)(e^(cos(t))-2cos(4t)), 2cos(t)(e^(cos(t))-2cos(4t)))"], TURN), ("damped", "Damped oscillation", &["y = 6e^(-x/5)cos(3x)", "y = 6e^(-x/5)", "y = -6e^(-x/5)"], TURN),
    ("fountain", "Fountain", &["y = 1.8x - 0.4x^2", "y = -1.8x - 0.4x^2", "y = 3x - 0.9x^2", "y = -3x - 0.9x^2", "y = 6x - 3.1x^2", "y = -6x - 3.1x^2"], TURN)];
pub const TURN: [f64; 2] = [0.0, 2.0 * std::f64::consts::PI];
/// What kind of reward it is, and its name.
pub fn reward_text(r: (&str, &str)) -> (&'static str, String) {
    let n = |a: Option<&str>| a.unwrap_or("").to_string();
    match r.0 { "mode" => ("Game mode", n(MODES.iter().find(|m| m.0 == r.1).map(|m| m.1))), "theme" => ("Theme", n(THEMES.iter().find(|m| m.0 == r.1).map(|m| m.1))), "curve" => ("Calculator curve", n(CURVES.iter().find(|m| m.0 == r.1).map(|m| m.1))), _ => ("Title", r.1.to_string()) }
}

/// Edexcel papers. Times and marks are from the published 9MA0 and 8MA0 specifications.
pub struct Paper { pub id: &'static str, pub lv: &'static str, pub code: &'static str, pub name: &'static str, pub mins: f64, pub marks: f64, pub parts: &'static [(&'static str, f64)] }
pub const PAPERS: [Paper; 5] = [
    Paper { id: "p1", lv: "A2", code: "9MA0/01", name: "Paper 1: Pure Mathematics 1", mins: 120.0, marks: 100.0, parts: &[("pure", 100.0)] },
    Paper { id: "p2", lv: "A2", code: "9MA0/02", name: "Paper 2: Pure Mathematics 2", mins: 120.0, marks: 100.0, parts: &[("pure", 100.0)] },
    Paper { id: "p3", lv: "A2", code: "9MA0/03", name: "Paper 3: Statistics and Mechanics", mins: 120.0, marks: 100.0, parts: &[("stats", 50.0), ("mech", 50.0)] },
    Paper { id: "a1", lv: "AS", code: "8MA0/01", name: "AS Paper 1: Pure Mathematics", mins: 120.0, marks: 100.0, parts: &[("pure", 100.0)] },
    Paper { id: "a2", lv: "AS", code: "8MA0/02", name: "AS Paper 2: Statistics and Mechanics", mins: 75.0, marks: 60.0, parts: &[("stats", 30.0), ("mech", 30.0)] }];
/// Difficulty changes only which questions are likely: weights for questions rated 1, 2 and 3.
pub const LEVELS: [(&str, &str, &str, [f64; 3]); 3] = [("easy", "Easier", "More short, direct questions.", [4.0, 1.0, 0.1]), ("std", "Exam standard", "The usual mix.", [1.0, 1.0, 1.0]), ("hard", "Harder", "More long, multi-step problems.", [0.1, 1.0, 5.0])];
pub const SIZES: [(&str, f64, f64, &str); 3] = [("full", 100.0, 120.0, "Full length"), ("half", 50.0, 60.0, "Half length"), ("short", 25.0, 30.0, "Short")];
pub fn level(id: &str) -> &'static (&'static str, &'static str, &'static str, [f64; 3]) { LEVELS.iter().find(|l| l.0 == id).unwrap_or(&LEVELS[1]) }

/// Edexcel subject boundaries, June 2026: raw marks out of 300 (9MA0) and 160 (8MA0). They move every year.
pub fn grades(lv: &str) -> (f64, &'static [(&'static str, f64)]) { if lv == "AS" { (160.0, &[("A", 113.0), ("B", 99.0), ("C", 85.0), ("D", 71.0), ("E", 58.0)]) } else { (300.0, &[("A*", 254.0), ("A", 210.0), ("B", 173.0), ("C", 136.0), ("D", 100.0), ("E", 64.0)]) } }
pub fn grade_for(pct: f64, lv: &str) -> &'static str { let (max, b) = grades(lv); b.iter().find(|g| pct * max / 100.0 >= g.1 - 1e-9).map_or("U", |g| g.0) }
/// The next grade up and how many more marks it needed.
pub fn next_grade(score: f64, marks: f64, lv: &str) -> Option<(&'static str, f64)> { let (max, b) = grades(lv); b.iter().filter(|g| score * max < g.1 * marks - 1e-9).last().map(|g| (g.0, (g.1 * marks / max - 1e-9).ceil() - score)) }
