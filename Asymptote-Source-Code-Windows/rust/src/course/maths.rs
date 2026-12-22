//! Asymptote's course: A-level Maths, 9MA0 and 8MA0. Four books, 45 chapters and their sections.
//! Each section names the question types that practise it.
use super::{Book, Ch, Paper};

pub const BOOKS: &[Book] = &[
    Book { id: "p1", name: "Pure Mathematics Year 1", short: "Pure 1", yr: "AS" }, Book { id: "s1", name: "Statistics and Mechanics Year 1", short: "Applied 1", yr: "AS" },
    Book { id: "p2", name: "Pure Mathematics Year 2", short: "Pure 2", yr: "A2" }, Book { id: "s2", name: "Statistics and Mechanics Year 2", short: "Applied 2", yr: "A2" }];
pub const STRANDS: &[(&str, &str)] = &[("pure", "Pure"), ("stats", "Statistics"), ("mech", "Mechanics")];
/// Topic names in the 9MA0 specification. Paper 3 topics are numbered from 1 again.
const SPEC_PURE: &[&str] = &["Proof", "Algebra and functions", "Coordinate geometry in the (x, y) plane", "Sequences and series", "Trigonometry", "Exponentials and logarithms", "Differentiation", "Integration", "Numerical methods", "Vectors"];
const SPEC_APPLIED: &[&str] = &["Statistical sampling", "Data presentation and interpretation", "Probability", "Statistical distributions", "Statistical hypothesis testing", "Quantities and units in mechanics", "Kinematics", "Forces and Newton’s laws", "Moments"];

/// AS or A-level, from the book.
/// Nothing in an AS chapter is left for later in this course.
pub fn later(_: &str) -> bool { false }
pub fn year(c: &Ch) -> &'static str { c.book().yr }
/// "Trigonometry (5.1, 5.3)" for each specification topic covered.
pub fn spec(c: &Ch) -> String {
    let names = if c.s == "pure" { SPEC_PURE } else { SPEC_APPLIED }; let mut g: Vec<(usize, Vec<&str>)> = vec![];
    for r in c.spec.split(' ') { let k: usize = r.split('.').next().unwrap().parse().unwrap(); match g.iter_mut().find(|e| e.0 == k) { Some(e) => e.1.push(r), None => g.push((k, vec![r])) } }
    g.iter().map(|(k, r)| format!("{} ({})", names[k - 1], r.join(", "))).collect::<Vec<_>>().join("; ")
}
pub const CHAPTERS: &[Ch] = &[
// ================================================================ Pure Mathematics Year 1
Ch { id: "p1-1", name: "Algebraic expressions", s: "pure", w: 1.0, pre: &[], reward: ("mode", "clinic"), spec: "2.1 2.2", old: &["alg"], notes: &[
    r"Index laws: $a^m\times a^n=a^{m+n}$, $a^m\div a^n=a^{m-n}$, $(a^m)^n=a^{mn}$.",
    r"Negative and fractional powers: $a^{-n}=\frac{1}{a^n}$ and $a^{\frac{m}{n}}=\left(\sqrt[n]{a}\right)^m$. Anything (except 0) to the power 0 is 1.",
    r"Factorise fully: take out common factors first, then look for a quadratic or the difference of two squares, $x^2-y^2=(x+y)(x-y)$.",
    r"Surds: $\sqrt{ab}=\sqrt{a}\sqrt{b}$. Simplify by taking out the largest square factor.",
    r"Rationalise $\frac{1}{a+\sqrt{b}}$ by multiplying top and bottom by $a-\sqrt{b}$."],
  secs: &[("Index laws", &["alg-idx", "idx-two"]), ("Expanding brackets", &["ex-brk", "ex-cub"]), ("Factorising", &["ex-fac", "fac-cub"]), ("Negative and fractional indices", &["idx-frac", "alg-idxeq", "alg-idx"]), ("Surds", &["srd-simp", "srd-brk"]), ("Rationalising denominators", &["alg-surd", "srd-eqn", "srd-geo"])] },
Ch { id: "p1-2", name: "Quadratics", s: "pure", w: 2.0, pre: &["p1-1"], reward: ("title", "Completer of Squares"), spec: "2.3 2.11", old: &["alg", "eqs"], notes: &[
    r"Quadratic formula: $x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}$.",
    r"Completing the square: $x^2+bx+c=\left(x+\frac{b}{2}\right)^2-\left(\frac{b}{2}\right)^2+c$. The turning point of $a(x+p)^2+q$ is $(-p,\,q)$.",
    r"Discriminant $b^2-4ac$: positive gives two distinct real roots, zero gives one repeated root, negative gives none.",
    r"Look for hidden quadratics: $x^4-5x^2+4$ is a quadratic in $x^2$.",
    r"To sketch a quadratic, find the shape, the intercepts with both axes and the turning point."],
  secs: &[("Solving quadratic equations", &["qua-form", "alg-hidden", "qua-word"]), ("Completing the square", &["alg-cts", "cts-rng"]), ("Functions", &["qua-fn", "alg-hidden"]), ("Quadratic graphs", &["qua-graph", "alg-cts", "qfn-ver"]), ("The discriminant", &["eqs-disc", "disc-k"]), ("Modelling with quadratics", &["qua-mod", "qua-prj", "qua-rev"])] },
Ch { id: "p1-3", name: "Equations and inequalities", s: "pure", w: 2.0, pre: &["p1-2"], reward: ("title", "Discriminant Detective"), spec: "2.4 2.5", old: &["eqs"], notes: &[
    r"Line meets curve: substitute the linear equation into the quadratic one, then find both variables for each solution.",
    r"After substituting, the discriminant tells you whether the line cuts the curve twice, touches it, or misses it.",
    r"Quadratic inequality: find the critical values and sketch. For $a>0$, “less than 0” is between the roots; “greater than 0” is outside them.",
    r"Outside the roots needs two separate inequalities joined with “or”.",
    r"Multiplying or dividing an inequality by a negative number reverses its direction.",
    r"On a graph, a solid line means $\le$ or $\ge$ and a dashed line means $<$ or $>$."],
  secs: &[("Linear simultaneous equations", &["sim-lin", "sim-word"]), ("Quadratic simultaneous equations", &["eqs-sim", "sim-xy"]), ("Simultaneous equations on graphs", &["sim-graph", "eqs-tan", "line-miss"]), ("Linear inequalities", &["inq-lin", "inq-num"]), ("Quadratic inequalities", &["eqs-ineq", "eqs-both", "inq-frac", "inq-word"]), ("Inequalities on graphs", &["inq-graph", "inq-cmp"]), ("Regions", &["inq-reg", "reg-sys"])] },
Ch { id: "p1-4", name: "Graphs and transformations", s: "pure", w: 2.0, pre: &["p1-3"], reward: ("mode", "sprint"), spec: "2.7 2.9", old: &["gra"], notes: &[
    r"A repeated factor $(x-a)^2$ makes a curve touch the $x$-axis at $a$; a single factor makes it cross.",
    r"$y=\frac{k}{x}$ has asymptotes $x=0$ and $y=0$. Both branches of $y=\frac{k}{x^2}$ are on the same side of the $x$-axis.",
    r"The solutions of $f(x)=g(x)$ are the $x$-coordinates where the two graphs meet.",
    r"$y=f(x)+a$ moves up $a$; $y=f(x+a)$ moves <b>left</b> $a$. Asymptotes move too.",
    r"$y=af(x)$ stretches vertically, scale factor $a$; $y=f(ax)$ stretches horizontally, scale factor $\frac{1}{a}$.",
    r"$y=-f(x)$ reflects in the $x$-axis; $y=f(-x)$ reflects in the $y$-axis."],
  secs: &[("Cubic graphs", &["gra-cubic", "gra-from"]), ("Quartic graphs", &["gra-quart", "qrt-bi"]), ("Reciprocal graphs", &["gra-recip"]), ("Points of intersection", &["gra-int", "gra-cnt"]), ("Translating graphs", &["gra-shift", "gra-recip", "gra-rsh", "gra-org"]), ("Stretching graphs", &["gra-stretch", "str-pt"]), ("Transforming functions", &["gra-tp", "trf-two"])] },
Ch { id: "p1-5", name: "Straight line graphs", s: "pure", w: 1.0, pre: &["p1-1"], reward: ("title", "Straight Shooter"), spec: "3.1", old: &["lin"], notes: &[
    r"Gradient $m=\frac{y_2-y_1}{x_2-x_1}$. Line through $(x_1,\,y_1)$: $y-y_1=m(x-x_1)$.",
    r"Parallel lines have equal gradients. Perpendicular gradients multiply to $-1$.",
    r"Distance between two points: $\sqrt{(x_2-x_1)^2+(y_2-y_1)^2}$.",
    r"For the area of a triangle on axes, use the axis intercepts as the base and height.",
    r"In a linear model, the gradient is a rate (per unit of $x$) and the intercept is the starting value."],
  secs: &[("y = mx + c", &["lin-grad", "lin-col"]), ("Equations of straight lines", &["lin-eqn", "lin-meet"]), ("Parallel and perpendicular lines", &["lin-pp", "lin-perp", "lin-rt"]), ("Length and area", &["lin-area", "lin-len"]), ("Modelling with straight lines", &["lin-mod", "gra-prop", "lin-plan"])] },
Ch { id: "p1-6", name: "Circles", s: "pure", w: 2.0, pre: &["p1-3", "p1-5"], reward: ("theme", "blueprint"), spec: "3.2", old: &["lin"], notes: &[
    r"The perpendicular bisector of $AB$ passes through the mid-point of $AB$ and has gradient $-\frac{1}{m}$.",
    r"Circle, centre $(a,\,b)$, radius $r$: $(x-a)^2+(y-b)^2=r^2$. Complete the square twice to find them.",
    r"Substitute a line into a circle: two solutions cut, one touches (a tangent), none misses.",
    r"A tangent is perpendicular to the radius at the point of contact.",
    r"The perpendicular from the centre to a chord bisects the chord.",
    r"The angle in a semicircle is $90°$, so a right-angled triangle in a circle has a diameter as its hypotenuse."],
  secs: &[("Midpoints and perpendicular bisectors", &["lin-perp"]), ("Equation of a circle", &["lin-circ", "lin-diam", "cir-k", "cir-eq"]), ("Intersections of straight lines and circles", &["cir-line", "cir-kx"]), ("Use tangent and chord properties", &["lin-circ", "cir-len", "cir-chd"]), ("Circles and triangles", &["cir-tri", "lin-diam"])] },
Ch { id: "p1-7", name: "Algebraic methods", s: "pure", w: 2.0, pre: &["p1-2"], reward: ("title", "Factor Theorist"), spec: "1.1 2.6", old: &["pol"], notes: &[
    r"Simplify an algebraic fraction by factorising the top and bottom, then cancelling common <b>factors</b>, never single terms.",
    r"Factor theorem: $(x-a)$ is a factor of $f(x)$ exactly when $f(a)=0$. For $(ax-b)$ test $f\left(\frac{b}{a}\right)$.",
    r"Once you have one linear factor of a cubic, divide to get a quadratic and factorise that.",
    r"Proof by deduction: write evens as $2n$, odds as $2n+1$, and finish with a clear conclusion.",
    r"Proof by exhaustion: split into cases that cover everything, and check each one.",
    r"One counter-example is enough to disprove a statement."],
  secs: &[("Algebraic fractions", &["par-simp", "afr-two"]), ("Dividing polynomials", &["pol-quot", "pol-rem"]), ("The factor theorem", &["pol-fact", "pol-unk", "pol-one", "pol-hid"]), ("Mathematical proof", &["prf-ded", "pol-proof", "prf-num"]), ("Methods of proof", &["prf-exh", "prf-cex"])] },
Ch { id: "p1-8", name: "The binomial expansion", s: "pure", w: 1.0, pre: &["p1-7"], reward: ("curve", "rose"), spec: "4.1", old: &["bin"], notes: &[
    r"Row $n$ of Pascal’s triangle gives the coefficients of $(a+b)^n$.",
    r"$\binom{n}{r}=\frac{n!}{r!(n-r)!}$, the number of ways of choosing $r$ from $n$.",
    r"$(a+b)^n=a^n+\binom{n}{1}a^{n-1}b+\binom{n}{2}a^{n-2}b^2+\ldots+b^n$ for a positive integer $n$.",
    r"Put brackets round the whole second term: $(3x)^2=9x^2$, not $3x^2$.",
    r"To approximate a power, choose $x$ so that the bracket becomes the number you want, then substitute."],
  secs: &[("Pascal’s triangle", &["bin-pas", "pas-two"]), ("Factorial notation", &["bin-fact", "fct-eq"]), ("The binomial expansion", &["bin-exp"]), ("Solving binomial problems", &["bin-coef", "bin-unk", "bin-two", "bin-eq"]), ("Binomial estimation", &["bin-exp", "bin-est"])] },
Ch { id: "p1-9", name: "Trigonometric ratios", s: "pure", w: 1.0, pre: &["p1-4"], reward: ("title", "Triangulator"), spec: "5.1 5.3", old: &["tri"], notes: &[
    r"Cosine rule: $a^2=b^2+c^2-2bc\cos A$. Use it with three sides, or two sides and the angle between them.",
    r"Sine rule: $\frac{a}{\sin A}=\frac{b}{\sin B}$. Use it with a side and its opposite angle.",
    r"Finding an angle with the sine rule can give two answers, $\theta$ and $180°-\theta$: the ambiguous case.",
    r"Area of a triangle: $\frac{1}{2}ab\sin C$, where $C$ is between $a$ and $b$.",
    r"$\sin$ and $\cos$ repeat every $360°$; $\tan$ repeats every $180°$ and has asymptotes at $\pm 90°,\,\pm 270°,\ldots$"],
  secs: &[("The cosine rule", &["tri-cos", "tri-side"]), ("The sine rule", &["tri-sine", "tri-amb"]), ("Areas of triangles", &["tri-area", "tri-cos"]), ("Solving triangle problems", &["tri-prob", "tri-two"]), ("Graphs of sine, cosine and tangent", &["tri-graph", "tri-cnt"]), ("Transforming trigonometric graphs", &["tri-trans", "tri-wave"])] },
Ch { id: "p1-10", name: "Trigonometric identities and equations", s: "pure", w: 2.0, pre: &["p1-9"], reward: ("curve", "wave"), spec: "5.3 5.5 5.7", old: &["tri"], notes: &[
    r"Identities: $\sin^2\theta+\cos^2\theta\equiv 1$ and $\tan\theta\equiv\frac{\sin\theta}{\cos\theta}$.",
    r"Second solutions: $\sin$: $180°-\theta$; $\cos$: $360°-\theta$; $\tan$: $\theta+180°$.",
    r"Exact values: $\sin 30°=\frac{1}{2}$, $\sin 45°=\frac{\sqrt{2}}{2}$, $\sin 60°=\frac{\sqrt{3}}{2}$, and $\cos\theta=\sin(90°-\theta)$.",
    r"For $\sin(2x+30°)$, change the interval first, find every value of the bracket, then solve for $x$.",
    r"Never divide by $\sin x$ or $\cos x$: factorise, or you lose solutions.",
    r"If an equation mixes $\sin^2x$ and $\cos x$, use the identity to write it all in one function."],
  secs: &[("Angles in all four quadrants", &["trg-quad", "trg-tri"]), ("Exact values of trigonometrical ratios", &["trg-exact", "exa-tri"]), ("Trigonometric identities", &["trg-prove", "prv-num"]), ("Simple trigonometric equations", &["trg-simple", "trg-sc"]), ("Harder trigonometric equations", &["tri-eq", "tre-lin"]), ("Equations and identities", &["tri-quad", "tri-factor", "trg-sq"])] },
Ch { id: "p1-11", name: "Vectors", s: "pure", w: 1.0, pre: &["p1-5"], reward: ("title", "Vector Navigator"), spec: "10.1 10.2 10.3 10.4 10.5", old: &["vec"], notes: &[
    r"Magnitude $|a\mathbf{i}+b\mathbf{j}|=\sqrt{a^2+b^2}$. Unit vector: divide by the magnitude.",
    r"$\overrightarrow{AB}=\mathbf{b}-\mathbf{a}$: finish minus start.",
    r"Parallel vectors are scalar multiples of each other.",
    r"To show points are collinear: parallel vectors <b>and</b> a shared point.",
    r"If a point divides $AB$ in the ratio $\lambda:\mu$, its position vector is $\mathbf{a}+\frac{\lambda}{\lambda+\mu}(\mathbf{b}-\mathbf{a})$.",
    r"Speed is the magnitude of velocity. Draw a diagram before finding a bearing."],
  secs: &[("Vectors", &["vec-geo", "vec-ratio"]), ("Representing vectors", &["vec-par", "vec-sum"]), ("Magnitude and direction", &["vec-unit", "vec-ab", "vec-modk"]), ("Position vectors", &["vec-ab"]), ("Solving geometric problems", &["vec-ratio", "vec-geo", "vec-col"]), ("Modelling with vectors", &["vec-bear", "vec-walk"])] },
Ch { id: "p1-12", name: "Differentiation", s: "pure", w: 3.0, pre: &["p1-4", "p1-7"], reward: ("theme", "chalkboard"), spec: "7.1 7.2 7.3", old: &["dif"], notes: &[
    r"First principles: $f'(x)=\lim_{h\to 0}\frac{f(x+h)-f(x)}{h}$.",
    r"$y=ax^n\Rightarrow\frac{dy}{dx}=anx^{n-1}$. Rewrite roots and fractions as powers first.",
    r"The tangent’s gradient is $\frac{dy}{dx}$ at the point; the normal’s is its negative reciprocal.",
    r"Increasing means $\frac{dy}{dx}\ge 0$; decreasing means $\frac{dy}{dx}\le 0$.",
    r"Stationary points: solve $\frac{dy}{dx}=0$. Then $\frac{d^2y}{dx^2}>0$ means minimum and $<0$ means maximum.",
    r"Optimisation: write the quantity in terms of one variable, differentiate, set to zero, and check it is a maximum or minimum."],
  secs: &[("Gradients of curves", &["dif-chord", "cho-lim"]), ("Finding the derivative", &["dif-first", "fst-cub"]), ("Differentiating xⁿ", &["dif-pow", "pow-rt"]), ("Differentiating quadratics", &["dif-quad", "quo-tan"]), ("Differentiating functions with two or more terms", &["dif-poly", "dif-exp", "dif-gra"]), ("Gradients, tangents and normals", &["dif-tan", "dif-tri"]), ("Increasing and decreasing functions", &["dif-inc", "dif-stat", "dif-dec"]), ("Second order derivatives", &["dif-sec", "sec-sat"]), ("Stationary points", &["dif-stat"]), ("Sketching gradient functions", &["dif-sketch", "skt-mcq"]), ("Modelling with differentiation", &["dif-opt", "dif-cost", "dif-box"])] },
Ch { id: "p1-13", name: "Integration", s: "pure", w: 3.0, pre: &["p1-12"], reward: ("curve", "heart"), spec: "8.1 8.2 8.3", old: &["int"], notes: &[
    r"$\int x^n\,dx=\frac{x^{n+1}}{n+1}+c$ for $n\ne -1$. Always include $+c$ on indefinite integrals.",
    r"Expand brackets and split fractions into separate powers of $x$ before integrating.",
    r"Use a given point to find $c$.",
    r"Area under a curve: $\int_a^b y\,dx$, the integral at $b$ minus the integral at $a$.",
    r"Area below the $x$-axis comes out negative, so split the integral where the curve crosses the axis.",
    r"Area between a curve and a line: integrate (top $-$ bottom) between the intersections."],
  secs: &[("Integrating xⁿ", &["int-pow", "pow-val"]), ("Indefinite integrals", &["int-indef", "ind-exp"]), ("Finding functions", &["int-curve", "int-twice"]), ("Definite integrals", &["int-ev", "int-def"]), ("Areas under curves", &["int-under", "int-rec"]), ("Areas under the x-axis", &["int-below", "blw-cub"]), ("Areas between curves and lines", &["int-area", "int-root"])] },
Ch { id: "p1-14", name: "Exponentials and logarithms", s: "pure", w: 2.0, pre: &["p1-4"], reward: ("title", "Log Whisperer"), spec: "6.1 6.2 6.3 6.4 6.5 6.6 6.7", old: &["exp"], notes: &[
    r"The gradient of $y=e^{kx}$ is $ke^{kx}$, so the rate of change is proportional to $y$.",
    r"$a^x=n\iff x=\log_a n$. $\ln x$ is the inverse of $e^x$.",
    r"$\log a+\log b=\log ab$, $\log a-\log b=\log\frac{a}{b}$, $k\log a=\log a^k$.",
    r"You cannot take the log of a negative number: check the solutions of log equations.",
    r"Linear form: $y=ax^n$ gives $\log y=n\log x+\log a$; $y=ab^x$ gives $\log y=x\log b+\log a$.",
    r"In $P=Ae^{kt}$, $A$ is the value when $t=0$. Comment on what happens as $t$ becomes large."],
  secs: &[("Exponential functions", &["exp-graph", "exp-asy"]), ("y = eˣ", &["exp-diff", "edx-tan"]), ("Exponential modelling", &["exp-model", "exp-hlf"]), ("Logarithms", &["log-def", "ldf-val"]), ("Laws of logarithms", &["log-laws", "exp-law", "log-dif"]), ("Solving equations using logarithms", &["exp-solve", "exp-two"]), ("Working with natural logarithms", &["log-ln", "exp-quad"]), ("Logarithms and non-linear data", &["exp-lin", "log-pow"])] },
// ================================================================ Statistics and Mechanics Year 1
Ch { id: "s1-1", name: "Data collection", s: "stats", w: 0.8, pre: &[], reward: ("title", "Sampler"), spec: "1.1", old: &["dat"], notes: &[
    r"A census asks everyone; a sample asks some. Samples are quicker and cheaper but may not represent the population.",
    r"Simple random: every member is equally likely to be chosen. Systematic: every $k$th member from a random start.",
    r"Stratified: $\frac{\text{number in stratum}}{\text{number in population}}\times$ sample size from each group, chosen at random.",
    r"Quota and opportunity samples need no sampling frame, but they are not random and can be biased.",
    r"Discrete data takes only certain values; continuous data can take any value in a range.",
    r"Large data set: May to October, 1987 and 2015. “tr” means less than 0.05 mm of rain, cloud cover is in oktas, windspeed in knots."],
  secs: &[("Populations and samples", &["smp-pop", "smp-str"]), ("Sampling", &["dat-samp", "smp-sys"]), ("Non-random sampling", &["smp-non", "smp-qta"]), ("Types of data", &["smp-type", "typ-cls"]), ("The large data set", &["lds-calc", "dat-lds"])] },
Ch { id: "s1-2", name: "Measures of location and spread", s: "stats", w: 1.2, pre: &["s1-1"], reward: ("title", "Data Wrangler"), spec: "2.3", old: &["dat"], notes: &[
    r"Mean $\bar{x}=\frac{\sum x}{n}$, or $\frac{\sum fx}{\sum f}$ from a table. For grouped data use the mid-points: it is an estimate.",
    r"Variance $\sigma^2=\frac{\sum x^2}{n}-\bar{x}^2$: “mean of the squares minus square of the mean”. Standard deviation is its square root.",
    r"Interpolation: lower boundary $+\frac{\text{places into the class}}{\text{class frequency}}\times$ class width.",
    r"Interquartile range $Q_3-Q_1$ and the interpercentile range ignore extreme values.",
    r"Coding $y=\frac{x-a}{b}$: $\bar{y}=\frac{\bar{x}-a}{b}$ and $\sigma_y=\frac{\sigma_x}{b}$ (the shift does not affect spread)."],
  secs: &[("Measures of central tendency", &["loc-cen", "dat-grp", "loc-miss"]), ("Other measures of location", &["dat-int", "loc-pct"]), ("Measures of spread", &["spr-ipr", "spr-grp"]), ("Variance and standard deviation", &["dat-sum", "dat-grp", "loc-com"]), ("Coding", &["spr-code", "dat-sum"])] },
Ch { id: "s1-3", name: "Representations of data", s: "stats", w: 1.0, pre: &["s1-2"], reward: ("curve", "cardioid"), spec: "2.1 2.4", old: &["dat"], notes: &[
    r"A common outlier rule: below $Q_1-1.5\times$ IQR or above $Q_3+1.5\times$ IQR. Use whichever rule the question gives.",
    r"Remove an outlier only if it is clearly an error: this is cleaning the data.",
    r"Box plots show the quartiles and the range, with outliers marked separately.",
    r"In a histogram, <b>area</b> is proportional to frequency: frequency density $=\frac{\text{frequency}}{\text{class width}}$.",
    r"Compare two data sets with one measure of location and one of spread, <b>in context</b>.",
    r"Use the median with the interquartile range, or the mean with the standard deviation: do not mix them."],
  secs: &[("Outliers", &["dat-box", "out-sd", "rep-out"]), ("Box plots", &["rep-box", "box-cmp"]), ("Cumulative frequency", &["rep-cum", "cum-int"]), ("Histograms", &["dat-hist", "rep-hist", "rep-den"]), ("Comparing data", &["rep-cmp", "cmp-sum"])] },
Ch { id: "s1-4", name: "Correlation", s: "stats", w: 0.7, pre: &["s1-2"], reward: ("title", "Line of Best Fit"), spec: "2.2", old: &["dat"], notes: &[
    r"Describe correlation as positive, negative or none, and then say what it means in context.",
    r"Correlation does not imply causation.",
    r"For the regression line of $y$ on $x$, $y=a+bx$: $b$ is the average change in $y$ for each extra 1 of $x$.",
    r"Only use it to estimate $y$ from $x$, and only within the range of the data (interpolation). Extrapolation is unreliable."],
  secs: &[("Correlation", &["cor-scat", "cor-cau"]), ("Linear regression", &["dat-reg", "cor-line", "cor-use"])] },
Ch { id: "s1-5", name: "Probability", s: "stats", w: 1.2, pre: &["s1-1"], reward: ("curve", "star"), spec: "3.1", old: &["prb"], notes: &[
    r"List or draw the sample space when outcomes are equally likely.",
    r"$P(A\text{ or }B)=P(A)+P(B)-P(A\text{ and }B)$. A Venn diagram shows why.",
    r"Mutually exclusive: $P(A\text{ and }B)=0$, so the circles do not overlap.",
    r"Independent: $P(A\text{ and }B)=P(A)\times P(B)$. Test this with numbers when asked to show it.",
    r"On a tree diagram, multiply along the branches and add between paths. Without replacement, the second set of branches changes."],
  secs: &[("Calculating probabilities", &["prb-calc", "prb-two"]), ("Venn diagrams", &["prb-venn", "prb-three", "prb-alg"]), ("Mutually exclusive and independent events", &["prb-ind", "prb-venn"]), ("Tree diagrams", &["prb-tree", "prb-lst"])] },
Ch { id: "s1-6", name: "Statistical distributions", s: "stats", w: 1.4, pre: &["s1-5"], reward: ("curve", "bell"), spec: "4.1", old: &["prb"], notes: &[
    r"The probabilities in a distribution add up to 1. Use this to find an unknown constant.",
    r"$X\sim B(n,\,p)$: $P(X=r)=\binom{n}{r}p^r(1-p)^{n-r}$.",
    r"Conditions: a fixed number of trials, two outcomes, constant probability, independent trials.",
    r"$P(X\ge k)=1-P(X\le k-1)$ and $P(X<k)=P(X\le k-1)$. Write it out before touching the calculator."],
  secs: &[("Probability distributions", &["prb-dist", "prb-uni"]), ("The binomial distribution", &["prb-bin", "bin-cond"]), ("Cumulative probabilities", &["bin-cum", "prb-bin", "bin-fit"])] },
Ch { id: "s1-7", name: "Hypothesis testing", s: "stats", w: 2.0, pre: &["s1-6"], reward: ("mode", "gauntlet"), spec: "5.1 5.2", old: &["hyp"], notes: &[
    r"State $H_0$ and $H_1$ in terms of the parameter $p$. One-tailed for a direction, two-tailed for “changed”.",
    r"Find the probability of a result <b>at least as extreme</b> as the one observed, assuming $H_0$.",
    r"Less than the significance level: reject $H_0$. For two tails, compare with half the level.",
    r"The critical region is the set of values that would lead you to reject $H_0$. The actual significance level is the probability of landing in it.",
    r"Conclude in context and without certainty: “there is sufficient evidence to suggest…”."],
  secs: &[("Hypothesis testing", &["hyp-lang", "hyp-one"]), ("Finding critical values", &["hyp-crit", "hyp-cr"]), ("One-tailed tests", &["hyp-one", "hyp-err"]), ("Two-tailed tests", &["hyp-two", "hyp-cr"])] },
Ch { id: "s1-8", name: "Modelling in mechanics", s: "mech", w: 0.6, pre: &[], reward: ("title", "Model Student"), spec: "6.1", old: &["kin"], notes: &[
    r"Particle: the mass acts at a point, and you can ignore rotation and air resistance.",
    r"Light: no mass, so the tension is the same all along the string. Inextensible: connected objects share the same acceleration.",
    r"Smooth: no friction. Uniform: the weight acts at the mid-point. Rigid: does not bend.",
    r"Convert to metres, kilograms and seconds first. To change km h⁻¹ to m s⁻¹, divide by 3.6.",
    r"Vectors have direction: displacement, velocity, acceleration, force, weight. Scalars do not: distance, speed, time, mass."],
  secs: &[("Constructing a model", &["mod-con", "con-rng"]), ("Modelling assumptions", &["mod-ass", "ass-eff"]), ("Quantities and units", &["mod-unit", "unt-spd"]), ("Working with vectors", &["mod-vec", "vcs-jrn"])] },
Ch { id: "s1-9", name: "Constant acceleration", s: "mech", w: 2.0, pre: &["s1-8", "p1-2"], reward: ("title", "SUVAT Pilot"), spec: "7.1 7.2 7.3", old: &["kin"], notes: &[
    r"Displacement–time graph: the gradient is velocity. Velocity–time graph: the gradient is acceleration and the area is displacement.",
    r"$v=u+at$, $\; s=\frac{1}{2}(u+v)t$, $\; v^2=u^2+2as$, $\; s=ut+\frac{1}{2}at^2$, $\; s=vt-\frac{1}{2}at^2$.",
    r"List $s,\,u,\,v,\,a,\,t$, fill in what you know, and choose the formula without the one you neither know nor want.",
    r"Choose a positive direction and stick to it. Moving freely under gravity with up as positive: $a=-9.8$.",
    r"At the highest point the velocity is zero, but the acceleration is still $g$ downwards."],
  secs: &[("Displacement–time graphs", &["kin-st", "dst-jrn"]), ("Velocity–time graphs", &["kin-vt", "vtg-unk"]), ("Constant acceleration formulae 1", &["kin-suvat", "kin-conv", "kin-two"]), ("Constant acceleration formulae 2", &["kin-suv2", "kin-stop"]), ("Vertical motion under gravity", &["kin-throw", "kin-drop"])] },
Ch { id: "s1-10", name: "Forces and motion", s: "mech", w: 2.2, pre: &["s1-9"], reward: ("theme", "night"), spec: "8.1 8.2 8.3 8.4", old: &["frc"], notes: &[
    r"Resultant force $F=ma$. Weight $W=mg$, with $g=9.8\text{ m s}^{-2}$ unless told otherwise.",
    r"At rest or at constant velocity, the resultant force is zero.",
    r"Connected particles: write one equation for each, or treat them as one when you do not need the tension.",
    r"Over a smooth pulley, the heavier particle has $Mg-T=Ma$ and the lighter one $T-mg=ma$.",
    r"Newton’s third law: the forces two objects exert on each other are equal and opposite.",
    r"With $g=9.8$, give answers to 2 or 3 significant figures."],
  secs: &[("Force diagrams", &["frc-diag", "dgm-eqm"]), ("Forces as vectors", &["frc-ij", "fij-eqm"]), ("Forces and acceleration", &["frc-lift", "frc-acc", "frc-stk"]), ("Motion in 2 dimensions", &["frc-vec", "frc-eqm"]), ("Connected particles", &["frc-tow", "tow-thr"]), ("Pulleys", &["frc-pulley", "frc-tab"])] },
Ch { id: "s1-11", name: "Variable acceleration", s: "mech", w: 1.4, pre: &["s1-9", "p1-13"], reward: ("title", "Rate Master"), spec: "7.4", old: &["kin"], notes: &[
    r"$v=\frac{ds}{dt}$ and $a=\frac{dv}{dt}=\frac{d^2s}{dt^2}$.",
    r"Go back by integrating: $v=\int a\,dt$ and $s=\int v\,dt$. Use the starting values to find each constant.",
    r"The greatest or least velocity is where $a=0$. The greatest displacement is where $v=0$.",
    r"Distance is not displacement if the particle changes direction: split the integral where $v=0$.",
    r"The constant acceleration formulae only work when $a$ is constant. They come from integrating $a$."],
  secs: &[("Functions of time", &["kin-fun", "fun-ret"]), ("Using differentiation", &["kin-var", "kin-const"]), ("Maxima and minima problems", &["kin-max", "max-vel"]), ("Using integration", &["kin-int", "kin-var", "kin-back"]), ("Constant acceleration formulae", &["kin-ca", "cac-der"])] },
// ================================================================ Pure Mathematics Year 2
Ch { id: "p2-1", name: "Algebraic methods", s: "pure", w: 1.5, pre: &["p1-7"], reward: ("title", "Contradictor"), spec: "1.1 2.6 2.10", old: &["par"], notes: &[
    r"Contradiction: assume the opposite, reason to something impossible, and conclude the original statement is true.",
    r"$\frac{\ldots}{(x-a)(x-b)}=\frac{A}{x-a}+\frac{B}{x-b}$. Substitute the roots to find $A$ and $B$.",
    r"A repeated factor needs two terms: $\frac{A}{x-a}+\frac{B}{(x-a)^2}$.",
    r"If the top has degree equal to or higher than the bottom, the fraction is improper: divide first.",
    r"To add fractions, use the product of the factors as a common denominator, without repeating shared factors."],
  secs: &[("Proof by contradiction", &["par-contra", "par-prf"]), ("Algebraic fractions", &["afr-mul", "afr-add"]), ("Partial fractions", &["par-two", "par-tri"]), ("Repeated factors", &["par-rep", "par-rpt"]), ("Algebraic division", &["afr-div", "par-imp"])] },
Ch { id: "p2-2", name: "Functions and graphs", s: "pure", w: 2.0, pre: &["p1-4"], reward: ("title", "Function Composer"), spec: "2.7 2.8 2.9", old: &["fun"], notes: &[
    r"$fg(x)$ means $g$ first, then $f$.",
    r"For the inverse: write $y=f(x)$, rearrange for $x$, swap letters. The domain of $f^{-1}$ is the range of $f$.",
    r"Only one-to-one functions have an inverse. Its graph is the reflection in $y=x$.",
    r"$|f(x)|=k$ gives two equations: $f(x)=k$ and $f(x)=-k$. Check each solution when the other side contains $x$.",
    r"$y=|f(x)|$ reflects the negative parts up; $y=f(|x|)$ mirrors the right-hand side in the $y$-axis."],
  secs: &[("The modulus function", &["mod-graph", "fun-mod"]), ("Functions and mappings", &["fun-map", "map-rng"]), ("Composite functions", &["fun-comp", "cmp-solve"]), ("Inverse functions", &["fun-inv", "fun-dom", "fun-fix"]), ("y = |f(x)| and y = f(|x|)", &["mod-sk", "msk-cnt"]), ("Combining transformations", &["fun-trans", "trn-pt"]), ("Solving modulus problems", &["mod-k", "fun-modineq", "mod-two"])] },
Ch { id: "p2-3", name: "Sequences and series", s: "pure", w: 2.0, pre: &["p1-14"], reward: ("theme", "highlighter"), spec: "4.2 4.3 4.4 4.5 4.6", old: &["seq"], notes: &[
    r"Arithmetic: $u_n=a+(n-1)d$, $S_n=\frac{n}{2}\left(2a+(n-1)d\right)$.",
    r"Geometric: $u_n=ar^{n-1}$, $S_n=\frac{a(1-r^n)}{1-r}$, and $S_\infty=\frac{a}{1-r}$ for $|r|<1$.",
    r"For “the least number of terms”, set up an inequality and use logs. Dividing by $\log r$ with $r<1$ reverses it.",
    r"For $\sum$ notation, write out the first few terms to see what kind of series it is.",
    r"Periodic sequences repeat: find the order, then split the sum into full cycles plus a remainder."],
  secs: &[("Arithmetic sequences", &["seq-nth", "nth-two"]), ("Arithmetic series", &["seq-ar", "seq-proof", "seq-least"]), ("Geometric sequences", &["geo-nth", "geo-k"]), ("Geometric series", &["geo-sum", "gsm-n"]), ("Sum to infinity", &["seq-geo", "geo-two"]), ("Sigma notation", &["seq-sig", "sig-geo"]), ("Recurrence relations", &["seq-rec", "rec-per"]), ("Modelling with series", &["seq-save", "seq-two"])] },
Ch { id: "p2-4", name: "Binomial expansion", s: "pure", w: 1.0, pre: &["p1-8", "p2-1"], reward: ("curve", "spiral"), spec: "4.1", old: &["bi2"], notes: &[
    r"$(1+x)^n=1+nx+\frac{n(n-1)}{2!}x^2+\frac{n(n-1)(n-2)}{3!}x^3+\ldots$ for $|x|<1$ and any rational $n$.",
    r"The first term must be 1: $(a+bx)^n=a^n\left(1+\frac{b}{a}x\right)^n$.",
    r"Valid when $\left|\frac{b}{a}x\right|<1$. For a combination, take the stricter condition.",
    r"Split a complicated fraction into partial fractions, then expand each one."],
  secs: &[("Expanding (1 + x)ⁿ", &["bi2-recip", "bi2-mul"]), ("Expanding (a + bx)ⁿ", &["bi2-exp", "bi2-unk", "bi2-est"]), ("Using partial fractions", &["bi2-pf", "bpf-rng"])] },
Ch { id: "p2-5", name: "Radians", s: "pure", w: 1.2, pre: &["p1-10"], reward: ("title", "Radian Native"), spec: "5.1 5.2 5.7", old: &["rad"], notes: &[
    r"$\pi$ radians $=180°$.",
    r"Arc length $l=r\theta$ and sector area $\frac{1}{2}r^2\theta$, with $\theta$ in radians.",
    r"Segment area $\frac{1}{2}r^2(\theta-\sin\theta)$.",
    r"Small angles: $\sin\theta\approx\theta$, $\tan\theta\approx\theta$, $\cos\theta\approx 1-\frac{\theta^2}{2}$.",
    r"Check whether the interval is in degrees or radians, and set your calculator to match."],
  secs: &[("Radian measure", &["rad-conv", "rcv-mix"]), ("Arc length", &["rad-arc", "rad-sec"]), ("Areas of sectors and segments", &["rad-sec", "rad-per", "rad-tan"]), ("Solving trigonometric equations", &["rad-eq", "req-quad"]), ("Small angle approximations", &["rad-small", "rad-app"])] },
Ch { id: "p2-6", name: "Trigonometric functions", s: "pure", w: 1.5, pre: &["p2-5"], reward: ("title", "Secant Agent"), spec: "5.3 5.4 5.5", old: &["tr2"], notes: &[
    r"$\sec\theta=\frac{1}{\cos\theta}$, $\cosec\theta=\frac{1}{\sin\theta}$, $\cot\theta=\frac{1}{\tan\theta}=\frac{\cos\theta}{\sin\theta}$.",
    r"$\sec$ and $\cosec$ never take values between $-1$ and $1$, and have asymptotes where $\cos$ or $\sin$ is zero.",
    r"$\sec^2\theta\equiv 1+\tan^2\theta$ and $\cosec^2\theta\equiv 1+\cot^2\theta$.",
    r"$\arcsin x$ and $\arctan x$ give values from $-\frac{\pi}{2}$ to $\frac{\pi}{2}$; $\arccos x$ gives values from $0$ to $\pi$."],
  secs: &[("Secant, cosecant and cotangent", &["sec-val", "svl-q"]), ("Graphs of sec x, cosec x and cot x", &["sec-graph", "sgr-rng"]), ("Using sec x, cosec x and cot x", &["sec-eq", "sec-prv"]), ("Trigonometric identities", &["tr2-sec", "sec-cot"]), ("Inverse trigonometric functions", &["tr2-arc", "arc-comp"])] },
Ch { id: "p2-7", name: "Trigonometry and modelling", s: "pure", w: 2.5, pre: &["p2-6"], reward: ("curve", "lissajous"), spec: "5.6 5.7 5.8 5.9", old: &["tr2"], notes: &[
    r"$\sin(A\pm B)\equiv\sin A\cos B\pm\cos A\sin B$ and $\cos(A\pm B)\equiv\cos A\cos B\mp\sin A\sin B$.",
    r"$\sin 2A\equiv 2\sin A\cos A$ and $\cos 2A\equiv\cos^2A-\sin^2A\equiv 2\cos^2A-1\equiv 1-2\sin^2A$.",
    r"$a\sin\theta+b\cos\theta\equiv R\sin(\theta+\alpha)$ with $R=\sqrt{a^2+b^2}$ and $\tan\alpha=\frac{b}{a}$. Its maximum is $R$.",
    r"In a proof, start from one side and work to the other.",
    r"In a model, the greatest and least values come from $\sin$ or $\cos$ being $\pm 1$."],
  secs: &[("Addition formulae", &["add-ex"]), ("Using the angle addition formulae", &["tr2-add", "add-tan"]), ("Double-angle formulae", &["dbl-val", "dvl-tan"]), ("Solving trigonometric equations", &["tr2-dbl", "dbl-eq"]), ("Simplifying a cos x ± b sin x", &["tr2-R", "rfm-max"]), ("Proving trigonometric identities", &["tr2-proof", "tpf-tan"]), ("Modelling with trigonometric functions", &["trg-mod", "trm-wave"])] },
Ch { id: "p2-8", name: "Parametric equations", s: "pure", w: 1.8, pre: &["p2-7"], reward: ("curve", "butterfly"), spec: "3.3 3.4", old: &["prm"], notes: &[
    r"Eliminate $t$ by rearranging one equation, or with $\sin^2t+\cos^2t\equiv 1$.",
    r"The domain of the Cartesian equation is the range of $x(t)$; its range is the range of $y(t)$.",
    r"To find where a curve meets a line, substitute both parametric equations into the line and solve for $t$.",
    r"In modelling, $t$ is usually time: check which values of $t$ make sense."],
  secs: &[("Parametric equations", &["prm-dom", "prm-rec"]), ("Using trigonometric identities", &["prm-cart", "pct-alg"]), ("Curve sketching", &["prm-sk", "psk-ell"]), ("Points of intersection", &["prm-int", "pin-line"]), ("Modelling with parametric equations", &["prm-mod", "pmd-prj"])] },
Ch { id: "p2-9", name: "Differentiation", s: "pure", w: 3.0, pre: &["p1-12", "p1-14", "p2-7"], reward: ("theme", "lcd"), spec: "7.1 7.2 7.3 7.4 7.5", old: &["df2"], notes: &[
    r"$\sin kx\to k\cos kx$, $\cos kx\to -k\sin kx$, $\tan kx\to k\sec^2kx$, $\ln x\to\frac{1}{x}$, $a^x\to a^x\ln a$.",
    r"Chain rule: $\frac{dy}{dx}=\frac{dy}{du}\times\frac{du}{dx}$.",
    r"Product: $(uv)'=uv'+vu'$. Quotient: $\left(\frac{u}{v}\right)'=\frac{vu'-uv'}{v^2}$.",
    r"Parametric: $\frac{dy}{dx}=\frac{dy}{dt}\div\frac{dx}{dt}$.",
    r"Implicit: differentiate $y$ terms and multiply by $\frac{dy}{dx}$; $xy\to x\frac{dy}{dx}+y$.",
    r"Convex: $\frac{d^2y}{dx^2}\ge 0$. Point of inflection: $\frac{d^2y}{dx^2}$ changes sign. Connected rates use the chain rule."],
  secs: &[("Differentiating sin x and cos x", &["df9-sin", "df2-first"]), ("Differentiating exponentials and logarithms", &["df2-ax", "df2-log"]), ("The chain rule", &["df2-chain", "chn-tan"]), ("The product rule", &["df2-prod", "df2-mix"]), ("The quotient rule", &["df2-quot", "qot-sta"]), ("Differentiating trigonometric functions", &["df9-trig", "d9-tan"]), ("Parametric differentiation", &["prm-tan", "prm-trig", "prm-nor"]), ("Implicit differentiation", &["df2-imp", "df2-inv"]), ("Using second derivatives", &["df2-inflex", "df2-cnv"]), ("Rates of change", &["df2-rate", "df2-cone"])] },
Ch { id: "p2-10", name: "Numerical methods", s: "pure", w: 1.8, pre: &["p2-9"], reward: ("curve", "damped"), spec: "9.1 9.2 9.3 9.5", old: &["num"], notes: &[
    r"A sign change of a <b>continuous</b> function on an interval means there is a root in it.",
    r"To show a root is correct to a given accuracy, test the function at the upper and lower bounds.",
    r"Iteration $x_{n+1}=g(x_n)$ converges near a root if $|g'(x)|<1$. Show it with a staircase or cobweb diagram.",
    r"Newton–Raphson: $x_{n+1}=x_n-\frac{f(x_n)}{f'(x_n)}$. It fails at or near a stationary point."],
  secs: &[("Locating roots", &["num-root", "num-fail", "num-bnd"]), ("Iteration", &["num-iter", "num-cob"]), ("The Newton–Raphson method", &["num-newton", "nwt-fail"]), ("Applications to modelling", &["num-mod", "nmd-bal"])] },
Ch { id: "p2-11", name: "Integration", s: "pure", w: 4.0, pre: &["p1-13", "p2-1", "p2-9"], reward: ("title", "Integrator"), spec: "7.6 8.2 8.3 8.4 8.5 8.6 8.7 8.8 9.4", old: &["in2", "deq"], notes: &[
    r"$\int f(ax+b)\,dx$: integrate as usual and divide by $a$. $\int\frac{f'(x)}{f(x)}\,dx=\ln|f(x)|+c$.",
    r"$\sin^2x$ and $\cos^2x$: use the $\cos 2x$ identities first.",
    r"Substitution: replace $dx$ and change the limits. By parts: $\int u\frac{dv}{dx}\,dx=uv-\int v\frac{du}{dx}\,dx$. For $\ln x$, take $u=\ln x$.",
    r"Split rational functions into partial fractions before integrating.",
    r"Parametric area: $\int y\,\frac{dx}{dt}\,dt$, changing the limits to $t$.",
    r"Trapezium rule: $\frac{h}{2}\left(y_0+y_n+2(y_1+\ldots+y_{n-1})\right)$. It over-estimates where the curve is convex.",
    r"Differential equations: separate the variables, integrate both sides with one constant, then use the initial condition to find it."],
  secs: &[("Integrating standard functions", &["int-std", "std-def"]), ("Integrating f(ax + b)", &["int-lin", "lin-def"]), ("Using trigonometric identities", &["in2-trig", "int-tn2"]), ("Reverse chain rule", &["in2-rev", "int-ln2"]), ("Integration by substitution", &["in2-sub", "sub-rt"]), ("Integration by parts", &["in2-parts", "in2-log", "int-ped"]), ("Partial fractions", &["in2-pf", "ipf-def"]), ("Finding areas", &["in2-btw", "prm-area", "in2-sum", "int-prm"]), ("The trapezium rule", &["num-trap", "trp-err"]), ("Solving differential equations", &["deq-sep", "deq-sq"]), ("Modelling with differential equations", &["deq-cool", "deq-tank", "deq-log", "deq-mix"])] },
Ch { id: "p2-12", name: "Vectors", s: "pure", w: 1.2, pre: &["p1-11"], reward: ("title", "Third Dimension"), spec: "10.1 10.2 10.3 10.4 10.5", old: &["ve3"], notes: &[
    r"$|a\mathbf{i}+b\mathbf{j}+c\mathbf{k}|=\sqrt{a^2+b^2+c^2}$.",
    r"Distance between points: the magnitude of $\mathbf{b}-\mathbf{a}$.",
    r"The angle $\mathbf{a}$ makes with the $x$-axis has $\cos\theta=\frac{a_1}{|\mathbf{a}|}$, and similarly for $y$ and $z$.",
    r"For an angle in a triangle, find the three side lengths and use the cosine rule.",
    r"In parallelogram $ABCD$: $\overrightarrow{AB}=\overrightarrow{DC}$."],
  secs: &[("3D coordinates", &["ve3-dist", "ve3-k"]), ("Vectors in 3D", &["ve3-unit", "ve3-ang"]), ("Solving geometric problems", &["ve3-para", "ve3-ang", "ve3-div"]), ("Application to mechanics", &["ve3-mech", "v3m-acc"])] },
// ================================================================ Statistics and Mechanics Year 2
Ch { id: "s2-1", name: "Regression, correlation and hypothesis testing", s: "stats", w: 1.2, pre: &["s1-4", "s1-7", "p1-14"], reward: ("title", "Correlation Cautious"), spec: "2.2 5.1", old: &["reg"], notes: &[
    r"Non-linear models: $\log y$ against $\log x$ is linear for $y=ax^n$; $\log y$ against $x$ is linear for $y=kb^x$.",
    r"The product moment correlation coefficient $r$ measures <b>linear</b> correlation: $-1\le r\le 1$.",
    r"Test $H_0:\rho=0$ against $\rho>0$, $\rho<0$ or $\rho\ne 0$. If $|r|$ is beyond the critical value, reject $H_0$.",
    r"For a two-tailed test, halve the significance level before using the table."],
  secs: &[("Exponential models", &["reg-log", "reg-exp"]), ("Measuring correlation", &["reg-pmcc", "pmc-dec"]), ("Hypothesis testing for zero correlation", &["reg-line", "reg-pmcc", "reg-neg"])] },
Ch { id: "s2-2", name: "Conditional probability", s: "stats", w: 1.2, pre: &["s1-5"], reward: ("title", "Given That"), spec: "3.1 3.2", old: &["cpr"], notes: &[
    r"$A\cap B$ is “both”, $A\cup B$ is “either or both”, and $A'$ is “not $A$”.",
    r"$P(A\,|\,B)=\frac{P(A\cap B)}{P(B)}$: the condition becomes the new total.",
    r"$A$ and $B$ are independent exactly when $P(A\,|\,B)=P(A)$.",
    r"On a tree diagram, second-stage branches are conditional probabilities.",
    r"To go backwards through a tree: the path you want, divided by all the paths that give the condition."],
  secs: &[("Set notation", &["cpr-set", "set-num"]), ("Conditional probability", &["cpr-table", "cpr-ind"]), ("Conditional probabilities in Venn diagrams", &["cpr-venn"]), ("Probability formulae", &["cpr-form", "cpr-venn", "vcp-alg"]), ("Tree diagrams", &["cpr-tree", "cpr-tst"])] },
Ch { id: "s2-3", name: "The normal distribution", s: "stats", w: 2.6, pre: &["s1-7", "s2-2"], reward: ("theme", "aurora"), spec: "4.2 4.3 5.3", old: &["nor"], notes: &[
    r"$X\sim N(\mu,\,\sigma^2)$: the second number is the <b>variance</b>.",
    r"About 68%, 95% and 99.7% of values lie within 1, 2 and 3 standard deviations. Points of inflection are at $\mu\pm\sigma$.",
    r"Standardise with $Z=\frac{X-\mu}{\sigma}$. With $\mu$ or $\sigma$ unknown, turn the probability into a $z$-value, then solve.",
    r"Approximating $B(n,\,p)$ for large $n$ and $p$ near $0.5$: $N(np,\,np(1-p))$ with a continuity correction.",
    r"Sample mean: $\bar{X}\sim N\left(\mu,\,\frac{\sigma^2}{n}\right)$. Use this in hypothesis tests about a mean."],
  secs: &[("The normal distribution", &["nor-shape", "shp-rul"]), ("Finding probabilities", &["nor-core", "nor-prob", "nor-bin"]), ("The inverse normal distribution function", &["nor-inv", "nor-mid"]), ("The standard normal distribution", &["nor-z", "zed-cmp"]), ("Finding μ and σ", &["nor-unk", "nor-two"]), ("Approximating a binomial distribution", &["nor-approx", "apx-two"]), ("Hypothesis testing with the normal distribution", &["nor-test", "nor-crt"])] },
Ch { id: "s2-4", name: "Moments", s: "mech", w: 1.2, pre: &["s1-10"], reward: ("title", "Perfectly Balanced"), spec: "9.1", old: &["mom"], notes: &[
    r"Moment $=$ force $\times$ <b>perpendicular</b> distance from the pivot (N m). For a force at an angle $\theta$, use $Fd\sin\theta$.",
    r"In equilibrium: clockwise moments equal anticlockwise moments about <b>any</b> point, and the forces balance.",
    r"Take moments about a point where an unknown force acts to remove it from the equation.",
    r"A uniform rod’s weight acts at its mid-point. For a non-uniform rod, let the distance to the centre of mass be $x$.",
    r"On the point of tilting about one support, the reaction at the other support is zero."],
  secs: &[("Moments", &["mom-one", "mmt-ang"]), ("Resultant moments", &["mom-res", "mrs-sum"]), ("Equilibrium", &["mom-beam", "mom-eq"]), ("Centres of mass", &["mom-non", "mom-cen"]), ("Tilting", &["mom-tilt", "tlt-plk"])] },
Ch { id: "s2-5", name: "Forces and friction", s: "mech", w: 1.6, pre: &["s1-10", "p1-10"], reward: ("title", "Friction Fighter"), spec: "8.5 8.6", old: &["fri"], notes: &[
    r"A force $F$ at angle $\theta$ has components $F\cos\theta$ next to the angle and $F\sin\theta$ opposite it.",
    r"On a slope at angle $\theta$: weight is $mg\sin\theta$ down the slope and $mg\cos\theta$ into it.",
    r"$F\le\mu R$, with equality when moving or about to move. Friction opposes motion.",
    r"Find $R$ by resolving perpendicular to the plane. A pull at an angle changes $R$."],
  secs: &[("Resolving forces", &["res-comp", "fri-res"]), ("Inclined planes", &["inc-smooth", "inc-two"]), ("Friction", &["fri-push", "fri-mu"])] },
Ch { id: "s2-6", name: "Projectiles", s: "mech", w: 2.0, pre: &["s1-9", "p1-10"], reward: ("curve", "fountain"), spec: "7.5", old: &["prj"], notes: &[
    r"Split the initial velocity: horizontal $U\cos\theta$, vertical $U\sin\theta$.",
    r"Horizontal velocity is constant; vertical motion has acceleration $g$ downwards.",
    r"Time links the two directions. At the highest point the vertical velocity is zero.",
    r"Assumptions: a particle, no air resistance, constant $g$.",
    r"Be ready to derive the time of flight, the range and the equation of the path."],
  secs: &[("Horizontal projection", &["prj-horiz", "hrz-tbl"]), ("Horizontal and vertical components", &["prj-comp", "cmp-vec"]), ("Projection at any angle", &["prj-angle", "prj-max", "prj-abv"]), ("Projectile motion formulae", &["prj-eqn", "eqn-wal"])] },
Ch { id: "s2-7", name: "Applications of forces", s: "mech", w: 2.2, pre: &["s2-4", "s2-5"], reward: ("title", "Master of Forces"), spec: "8.2 8.4 8.5 8.6 9.1", old: &["fri", "mom"], notes: &[
    r"In equilibrium, the forces balance in <b>any</b> two perpendicular directions. Choose the directions that make the algebra easiest.",
    r"On the point of sliding up, friction acts down the plane; on the point of sliding down, it acts up the plane.",
    r"Ladders: resolve both ways and take moments about the foot. Friction at the ground balances the reaction at a smooth wall.",
    r"If a particle comes to rest on a slope, compare $mg\sin\theta$ with $\mu R$ to see whether it slides back.",
    r"Connected particles on slopes: one equation along the plane for each, with the same tension and acceleration."],
  secs: &[("Static particles", &["fri-eq", "stt-str"]), ("Modelling with statics", &["sta-mod", "sta-hor"]), ("Friction and static particles", &["sta-fric", "stf-min"]), ("Static rigid bodies", &["mom-ladder", "lad-mu"]), ("Dynamics and inclined planes", &["fri-slope", "fri-up"]), ("Connected particles", &["fri-pull", "con-cut"])] },
Ch { id: "s2-8", name: "Further kinematics", s: "mech", w: 1.6, pre: &["s2-6", "p2-9"], reward: ("title", "Master of Motion"), spec: "7.3 7.4 7.5", old: &["kn2"], notes: &[
    r"The constant acceleration formulae work with vectors: $\mathbf{v}=\mathbf{u}+\mathbf{a}t$ and $\mathbf{r}=\mathbf{r}_0+\mathbf{u}t+\frac{1}{2}\mathbf{a}t^2$.",
    r"For a projectile in vector form, $\mathbf{a}=-9.8\mathbf{j}$.",
    r"Differentiate or integrate each component separately; the constant of integration is a vector.",
    r"Speed is the magnitude of velocity.",
    r"Moving parallel to $\mathbf{i}$ means the $\mathbf{j}$ component of velocity is zero."],
  secs: &[("Vectors in kinematics", &["kn2-suvat", "kn2-mee", "kn2-dir"]), ("Vector methods with projectiles", &["kn2-prj", "k2-prj"]), ("Variable acceleration in one dimension", &["kn2-var", "k2-exp"]), ("Differentiating vectors", &["kn2-calc", "k2-ang"]), ("Integrating vectors", &["kn2-int", "k2-igr"])] },
];


pub const THEMES: &[(&str, &str)] = &[("paper", "Graph paper"), ("blueprint", "Blueprint"), ("chalkboard", "Chalkboard"), ("night", "Night shift"), ("highlighter", "Highlighter"), ("lcd", "Old calculator"), ("aurora", "Aurora")];

pub const PAPERS: &[Paper] = &[
    Paper { id: "p1", lv: "A2", code: "9MA0/01", name: "Paper 1: Pure Mathematics 1", mins: 120.0, marks: 100.0, parts: &[("pure", 100.0)] },
    Paper { id: "p2", lv: "A2", code: "9MA0/02", name: "Paper 2: Pure Mathematics 2", mins: 120.0, marks: 100.0, parts: &[("pure", 100.0)] },
    Paper { id: "p3", lv: "A2", code: "9MA0/03", name: "Paper 3: Statistics and Mechanics", mins: 120.0, marks: 100.0, parts: &[("stats", 50.0), ("mech", 50.0)] },
    Paper { id: "a1", lv: "AS", code: "8MA0/01", name: "AS Paper 1: Pure Mathematics", mins: 120.0, marks: 100.0, parts: &[("pure", 100.0)] },
    Paper { id: "a2", lv: "AS", code: "8MA0/02", name: "AS Paper 2: Statistics and Mechanics", mins: 75.0, marks: 60.0, parts: &[("stats", 30.0), ("mech", 30.0)] }];

/// Edexcel subject boundaries, June 2026: raw marks out of 300 (9MA0) and 160 (8MA0). They move every year.
pub fn grades(lv: &str, _: &[String]) -> (f64, &'static [(&'static str, f64)]) { if lv == "AS" { (160.0, &[("A", 113.0), ("B", 99.0), ("C", 85.0), ("D", 71.0), ("E", 58.0)]) } else { (300.0, &[("A*", 254.0), ("A", 210.0), ("B", 173.0), ("C", 136.0), ("D", 100.0), ("E", 64.0)]) } }
