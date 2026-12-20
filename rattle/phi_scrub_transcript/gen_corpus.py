# Made-up lines for the differential test. Nothing here is real data.
import json, random, re, sys
R = random.Random(20261219)
root = sys.argv[2] if len(sys.argv) > 2 else "./"
seeds = []
lib = open(root + "src/lib.rs", encoding="utf-8").read()
tests = lib[lib.index("mod tests"):]
for m in re.finditer(r'"((?:[^"\\]|\\.)*)"', tests):
    s = m.group(1)
    if "\\" in s or "{" in s or s.startswith("../"): continue
    seeds.append(s)
for line in open(root + "README.md", encoding="utf-8"):
    line = line.rstrip("\n")
    for m in re.finditer(r'`([^`]+)`', line): seeds.append(m.group(1))
    if line.strip(): seeds.append(line.strip())
for line in open(root + "vectors/cases.jsonl", encoding="utf-8"):
    if line.strip():
        v = json.loads(line); seeds.append(v["in"]); seeds.append(v["out"])
# Lines for the rules of the resync: tabs between digit groups, a maybe beside a month, digit words
# in a row, compounds with a firm number part, possessives, and masks with letters in them.
seeds += [
    "123\t(\t(\t4567", "call 555\t010\t0199 now", "1234\t-\t-\t567", "12\t34\t56\t78 and 1\t2\t3",
    "may second, or the first of june", "may second", "the first of june", "second of may", "march first",
    "april one", "the second of the month", "one august", "first of all", "jan second or sept first",
    "zip oh one oh one oh", "oh one oh one", "one one one and double one", "no one", "oh no", "one o one",
    "double double", "triple one", "oh oh", "a forty-five-year-old with a sixteen-year-old",
    "forty-five-year-old", "a two-hundred-dollar fee, unit-five, twelve's fine", "twelve's", "TWELVE'S",
    "twelve's-old", "five's a crowd", "one-on-one time, second-hand, first-class", "hundred's", "million-dollar",
    "one's", "seven-", "-seven", "seven--eight", "x-seven-y", "she is forty-five, he is twelve",
    "5s.t and #st and ##th.", "5s.t", "#th", "#-#th", "a#th", "#a", "#TH", "#.th", "(###) ###-####", "#x#",
    "ten twenty hundred", "a hundred people, one hundred people", "ninety's", "nine-to-five", "(twenty-one)",
    "my sister georgia is in virginia", "christian dakota india kenya", "i'm twelve and he's forty",
]
seeds = [s for s in seeds if "\n" not in s]
compounds = "forty-five-year-old sixteen-year-old two-hundred-dollar unit-five twelve's five's one-on-one second-hand first-class hundred's million-dollar ninety's nine-to-five one's seven's ten-year 5s.t #th #st ##nd x#th one-two mid-forty".split()
sizes = "hundred thousand million billion".split()
ones = "zero oh o naught nought one two three four five six seven eight nine double first second third fourth fifth sixth seventh eighth ninth".split()
tens = "ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty thirty forty fifty sixty seventy eighty ninety triple tenth eleventh twelfth thirteenth fourteenth fifteenth sixteenth seventeenth eighteenth nineteenth twentieth thirtieth".split()
joiners = "um uh er hundred thousand and slash dash hyphen of".split()
months = "january february july september october november december feb apr jun jul aug sep sept oct nov dec may march mar april june august jan".split()
tlds = "com net org edu gov io co us uk ca info biz me ai health".split()
mail = "at dot underscore dash hyphen at at dot dot".split()
names = "pat doe sam lee example mail clinic office acme pat.doe example.com example.co.uk a.b .com x.org pat@example pat@example.com @home me@ a@b@c".split()
filler = "the a an that this my your our their some any us me you them it him her look there here be is are was were up out find visit online website site located available go going check works work call born on in to it's i'll number birthday okay thanks please room floor about years day time one-time o'clock half caf\u00e9 se\u00f1or n\u00famero".split()
punct = [",", ".", "!", "?", "-", "(", ")", "/", ":", ";", "#", "--", "...", "'", "$", "_", "*", "&"]
def digits():
    k = R.choice([1,1,2,3,3,4,4,5,6,7,8,10])
    s = "".join(R.choice("0123456789") for _ in range(k))
    f = R.random()
    if f < .08: return s + R.choice(["st","nd","rd","th","TH","Nd","s","x"])
    if f < .2:
        sep = R.choice("-/.,_:()# ")
        return sep.join("".join(R.choice("0123456789#") for _ in range(R.randint(0,4))) for _ in range(R.randint(2,4))).strip() or s
    if f < .26: return "%d/%d/%d" % (R.randint(1,12), R.randint(1,31), R.choice([90, 1990, 5, 12345]))
    if f < .3: return "%02d-%02d-%d" % (R.randint(1,12), R.randint(1,31), R.randint(1950, 2020))
    if f < .33: return "$" + s + "," + s
    return s
def case(w):
    f = R.random()
    if f < .1: return w.upper()
    if f < .2: return w.capitalize()
    if f < .23: return "".join(c.upper() if R.random() < .5 else c for c in w)
    return w
def word():
    f = R.random()
    if f < .03: w = R.choice(compounds)
    elif f < .05: w = R.choice(sizes)
    elif f < .22: w = R.choice(ones)
    elif f < .30: w = R.choice(tens)
    elif f < .40: w = R.choice(joiners)
    elif f < .48: w = R.choice(months)
    elif f < .56: w = R.choice(tlds)
    elif f < .68: w = R.choice(mail)
    elif f < .76: w = R.choice(names)
    elif f < .90: w = digits()
    elif f < .93: w = R.choice(punct)
    else: w = R.choice(filler)
    w = case(w)
    f = R.random()
    if f < .05: w = w + "-" + case(R.choice(ones + tens + ["5", "x", ""]))
    elif f < .07: w = w + R.choice(["'s", "'S", "'s-old", "-year-old"])
    if f > .93: w = w + R.choice(punct)
    if f > .97: w = R.choice(punct) + w
    return w
def gap():
    f = R.random()
    if f < .9: return " "
    if f < .94: return "  "
    if f < .97: return "\t"
    if f < .98: return "\r"
    if f < .99: return " \t "
    return R.choice(["\x0b", "\x0c", "\r\r", "   "])
def rand_line():
    n = R.choice([0,1,2,3,4,5,6,8,10,12,15,20])
    s = "".join(word() + gap() for _ in range(n))
    f = R.random()
    if f < .7: s = s.rstrip(" \t\r\x0b\x0c")
    if f > .95: s = gap() + s
    return s
def mutate(s):
    ws = s.split(" ")
    for _ in range(R.randint(0, 3)):
        k = R.randrange(len(ws) + 1); ws.insert(k, word())
    if R.random() < .2 and ws: ws.pop(R.randrange(len(ws)))
    return gap().join(ws) if R.random() < .1 else " ".join(ws)
total = int(sys.argv[1])
out = sys.stdout.buffer
count = 0
for s in seeds:
    out.write(s.encode("utf-8") + b"\n"); count += 1
while count < total:
    f = R.random()
    s = mutate(R.choice(seeds)) if f < .25 else rand_line()
    e = R.random()
    end = b"\n" if e < .93 else (b"\r\n" if e < .98 else b"\r\r\n")
    out.write(s.encode("utf-8") + end); count += 1
out.write("last line has no line feed five five five oh one two three".encode())
