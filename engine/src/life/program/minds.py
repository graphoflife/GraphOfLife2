ABOUT_ITSELF = $own_real  # what an agent is asked about itself

ABOUT_OTHERS = $other_questions  # what it is asked about each of its neighbours

def look_inside():
    # What everybody answers about itself.
    @!at_random| return {a: mind[a].itself(a) for a in near}
    @at_random| return {a: by_chance(a, a, ABOUT_ITSELF) for a in near}

def look_around():
    # What everybody answers about each of its neighbours. All look at the same moment.
    @at_random| return {(a, b): by_chance(a, b, ABOUT_OTHERS) for a in near for b in near[a]}
    @!at_random&!talk| return {(a, b): mind[a].about(a, b) for a in near for b in near[a]}
    @talk{
    views = {(a, b): mind[a].about(a, b) for a in near for b in near[a]}
    for (a, b), view in views.items():
        @all_talk| near[b][a]["heard"] = view["message"]
        @!all_talk| near[b][a]["heard"] = view.get("message", [0] * $says)
    return views
    @}

# The number of each question, and how many answers it has.
@when at_random
QUESTIONS = {
    $random_questions
}

def by_chance(me, other, questions):
    # No mind is asked here: chance gives all answers. This is a test.
    dice = luck("dice", me, other)
    return {question: below(mix2(dice, QUESTIONS[question][0]), QUESTIONS[question][1]) for question in questions}

class Tag:
    # No mind is ever asked here. But copies of one mind play on one side.

    @tag_makes{
    def __init__(self, make):
        self.make = make

    @}
    @+.changed{
    def changed(self, dice):
        @tag_makes| return Tag(self.make)
        @!tag_makes| return Tag()
    @}

    @+.mixed{
    def mixed(self, other, dice):
        @tag_makes| return Tag(self.make)
        @!tag_makes| return Tag()
    @}
    @!+.changed&!+.mixed&!tag_makes| pass

def copied(old, dice):
    # A copy of a mind$with_mistake.
    @always_wrong| return old.changed(mix2(dice, 1))
    @!always_wrong{
    if unit(dice) < $mistakes:
        return old.changed(mix2(dice, 1))
    return old
    @}

def mixed_mind(one, two, dice):
    # Each part of the new mind comes from one of the two.
    if one is two:
        return one
    if dice & 1:
        one, two = two, one
    @one_make| return one.mixed(two, mix2(dice, 1))
    @!one_make&!tag_makes| return one.mixed(two, mix2(dice, 1)) if type(one) is type(two) else one
    @!one_make&tag_makes| return one.mixed(two, mix2(dice, 1)) if one.make == two.make else one

def sign(x):
    # -1, 0 or 1.
    return (x > 0) - (x < 0)

def richer(me, other):
    # 0: the other one is poorer, 1: as rich, 2: richer.
    return sign(tokens[other] - tokens[me]) + 1

def wealth(me):
    # 0: it has less than one token for itself and each link, 1: at least one, 2: at least two.
    return min(tokens[me] // (len(near[me]) + 1), 2)

def fortune(me):
    # 0: it lost in the last contest, 1: neither, 2: it won.
    return sign(gain[me]) + 1

def last_deed(me, other):
    # What the other one did to me last. A stranger did nothing yet.
    @strangers| return near[other][me]["did"] if other in near[me] else 0
    @!strangers| return near[other][me]["did"]

@table-rich| # The questions to a mind: the number of the first answer, in how many cases it is asked, how many answers there are.
@!table-rich| # The questions to a mind: the number of each, and how many answers there are.
@when table&!two_tables
QUESTIONS = {
    $table_questions
}

def new_table(dice):
    # A mind drawn by chance.
    @table-rich{
    answers = {}
    for question, (first, cases, many) in QUESTIONS.items():
        answers[question] = [below(mix2(dice, first + 9 * case), many) for case in range(cases)]
    return Table(answers)
    @}
    @!table-rich| return Table({question: below(mix2(dice, k), many) for question, (k, many) in QUESTIONS.items()})

@when !two_tables
class Table:
    # A mind: a table with one answer to each question$in_each_case.
    @rules| looks = ()  # it has no rules that others could know

    def __init__(self, answers):
        self.answers = answers

    @+.itself{
    def itself(self, me):
        @table-rich&!table-luck| case = wealth(me)
        @table-luck| case = 3 * wealth(me) + fortune(me)
        @table-rich| return {question: self.answers[question][case] for question in $own_questions}
        @!table-rich| return {question: self.answers[question] for question in $own_questions}

    @}
    @+.about{
    def about(self, me, other):
        @table-rich| case = richer(me, other)
        @table-deeds| case = $deeds * case + last_deed(me, other)
        @table-signs| case = 3 * case + mind[other].itself(other)["sign"]
        @table-rich| return {question: self.answers[question][case] for question in ABOUT_OTHERS}
        @!table-rich| return {question: self.answers[question] for question in ABOUT_OTHERS}

    @}
    @+.changed{
    def changed(self, dice):
        # One answer becomes another one.
        question = pick($table_asked, mix2(dice, 1))
        @table-rich{
        first, cases, many = QUESTIONS[question]
        case = below(mix2(dice, 2), cases)
        answers = list(self.answers[question])
        answers[case] = another(answers[case], many, mix2(dice, 3))
        return Table({**self.answers, question: answers})
        @}
        @!table-rich{
        k, many = QUESTIONS[question]
        return Table({**self.answers, question: another(self.answers[question], many, mix2(dice, 3))})
        @}

    @}
    @+.mixed{
    def mixed(self, other, dice):
        # Each answer comes from the one or the other.
        answers = {}
        @table-rich{
        for question, (first, cases, many) in QUESTIONS.items():
            answers[question] = [
                (other if mix2(dice, first + 9 * case) & 1 else self).answers[question][case] for case in range(cases)
            ]
        @}
        @!table-rich{
        for question, (k, many) in QUESTIONS.items():
            answers[question] = (other if mix2(dice, k) & 1 else self).answers[question]
        @}
        return Table(answers)

    @}

# The questions to each kind of mind: the number of the first answer, how many cases it can tell apart (who is richer, what
# happened last, which sign the other one shows), and how many answers there are.
@when two_tables
QUESTIONS = {
    "$minds": {
        $table_questions
    },
    "$rival": {
        $rival_questions
    },
}

# Which answers mistakes change.
@when two_tables
ASKED = {
    "$minds": $table_asked,
    "$rival": $rival_asked,
}

def new_table_of(kind, dice):
    # A mind drawn by chance.
    answers = {}
    for question, (first, sizes, many) in QUESTIONS[kind].items():
        answers[question] = [below(mix2(dice, first + 9 * case), many) for case in range(prod(sizes))]
    return Table(kind, answers)

@when two_tables
class Table:
    # A mind: a table with one answer to each question in each case that it can tell apart.
    @rules| looks = ()  # it has no rules that others could know

    def __init__(self, kind, answers):
        self.kind = kind
        self.answers = answers

    def answer(self, question, seen):
        # A mind that tells less apart takes the nearest case that it knows.
        case = 0
        for n, x in zip(QUESTIONS[self.kind][question][1], seen):
            case = n * case + min(x, n - 1)
        return self.answers[question][case]

    @+.itself{
    def itself(self, me):
        @has-contest| seen = wealth(me), fortune(me), 0
        @!has-contest| seen = wealth(me), 0, 0
        return {question: self.answer(question, seen) for question in $own_questions}

    @}
    @+.about{
    def about(self, me, other):
        @has-contest| last = last_deed(me, other)
        @!has-contest| last = 0
        @shows| shown = mind[other].itself(other)["sign"]
        @!shows| shown = 0
        return {question: self.answer(question, (richer(me, other), last, shown)) for question in ABOUT_OTHERS}

    @}
    @+.changed{
    def changed(self, dice):
        # One answer becomes another one.
        question = pick(ASKED[self.kind], mix2(dice, 1))
        first, sizes, many = QUESTIONS[self.kind][question]
        case = below(mix2(dice, 2), prod(sizes))
        answers = list(self.answers[question])
        answers[case] = another(answers[case], many, mix2(dice, 3))
        return Table(self.kind, {**self.answers, question: answers})

    @}
    @+.mixed{
    def mixed(self, other, dice):
        # Each answer comes from the one or the other.
        answers = {}
        for question, (first, sizes, many) in QUESTIONS[self.kind].items():
            answers[question] = [
                (other if mix2(dice, first + 9 * case) & 1 else self).answer(question, seen)
                for case, seen in enumerate(product(*map(range, sizes)))
            ]
        return Table(self.kind, answers)

    @}

@when rules&has-contest
# The questions to a mind: how many answers there are, and how many different things can have happened last.
CHOICES = {
    $rules_questions
}

@when rules&!has-contest
# The questions to a mind, and how many answers there are.
CHOICES = {
    $rules_questions
}

class Rules:
    # A mind: a list of rules. The first one that fits decides. A rule holds a question and an answer, and then when it
    @has-contest{
    # fits: how rich somebody is, what happened last (0: that does not matter, else one more than the case), and an
    # answer that must stand somewhere in the rules of the other one.
    @}
    @!has-contest{
    # fits: how rich somebody is (0: that does not matter, else one more than the case), and an answer that must stand
    # somewhere in the rules of the other one.
    @}

    def __init__(self, rules):
        self.rules = rules
        self.looks = {rule[:2] for rule in rules}

    @+.itself{
    def itself(self, me):
        @has-contest| seen = wealth(me), fortune(me), self
        @!has-contest| seen = wealth(me), self
        @!shows| return {question: self.answer(question, *seen) for question in ABOUT_ITSELF}
        @shows| return {**{question: self.answer(question, *seen) for question in ABOUT_ITSELF}, "sign": 0}

    @}
    @+.about{
    def about(self, me, other):
        @has-contest| seen = richer(me, other), last_deed(me, other), mind[other]
        @!has-contest| seen = richer(me, other), mind[other]
        return {question: self.answer(question, *seen) for question in ABOUT_OTHERS}

    @}
    @has-contest{
    def answer(self, question, rich, last, whom):
        for asks, answer, if_rich, if_last, if_looks in self.rules:
            fits = if_rich in (0, rich + 1) and if_last in (0, last + 1)
            if asks == question and fits and (not if_looks or if_looks in whom.looks):
                return answer
        return 0  # no rule fits
    @}
    @!has-contest{
    def answer(self, question, rich, whom):
        for asks, answer, if_rich, if_looks in self.rules:
            if asks == question and if_rich in (0, rich + 1) and (not if_looks or if_looks in whom.looks):
                return answer
        return 0  # no rule fits
    @}

    @+.changed{
    def changed(self, dice):
        # One mistake. Not every try changes something: an empty list has no rule to lose.
        for t in count():
            rules = self.tried(mix2(dice, t))
            if rules != self.rules:
                return Rules(rules)

    def tried(self, dice):
        rules = list(self.rules)
        what, draw = below(mix2(dice, 1), 6), mix2(dice, 3)
        if what == 0 and len(rules) < 64:
            # A new rule comes in, somewhere before the last one that asks the same.
            new = new_rule(pick(list(CHOICES), mix2(draw, 5)), mix2(draw, 6))
            same = [k for k, rule in enumerate(rules) if rule[0] == new[0]]
            at = below(mix2(dice, 4), (same[-1] if same else len(rules)) + 1)
            insert(rules, at, new, mix2(dice, 5))
        elif what > 0 and rules:
            at = below(mix2(dice, 2), len(rules))
            @has-contest{
            question, answer, rich, last, looks = rules[at]
            answers, lasts = CHOICES[question]
            @}
            @!has-contest| question, answer, rich, looks = rules[at]
            if what == 2:
                @has-contest| answer = another(answer, answers, draw)
                @!has-contest| answer = another(answer, CHOICES[question], draw)
            elif what == 3:
                rich = another(rich, 4, draw)
            @has-contest{
            elif what == 4:
                last = another(last, lasts + 1, draw)
            @}
            elif what == 5:
                looks = known(draw)
            @has-contest| rules[at] = question, answer, rich, last, looks
            @!has-contest| rules[at] = question, answer, rich, looks
            if what == 1:
                del rules[at]
        return rules

    @}
    @+.mixed{
    def mixed(self, other, dice):
        # The first rules come from the one, the rest from the other.
        first, rest = (other.rules, self.rules) if dice & 1 else (self.rules, other.rules)
        at = below(mix2(dice, 1), min(len(first), len(rest)) + 1)
        return Rules(first[:at] + rest[at:])

    @}

def new_rules(dice):
    # A mind drawn by chance: an answer to each question, and before them one exception for each.
    rules = []
    for k, question in enumerate(CHOICES):
        answer = new_rule(question, mix2(dice, k))[1]
        @has-contest| rules.append((question, answer, 0, 0, None))
        @!has-contest| rules.append((question, answer, 0, None))
    for k, question in enumerate(CHOICES):
        insert(rules, 0, new_rule(question, mix2(dice, 100 + k)), mix2(dice, 200 + k))
    return Rules(rules)

def new_rule(question, dice):
    @has-contest{
    answers, lasts = CHOICES[question]
    rich, last = condition(3, mix2(dice, 1)), condition(lasts, mix2(dice, 2))
    return question, below(mix2(dice, 0), answers), rich, last, known(mix2(dice, 3))
    @}
    @!has-contest| return question, below(mix2(dice, 0), CHOICES[question]), condition(3, mix2(dice, 1)), known(mix2(dice, 3))

def condition(n, dice):
    # Half of all rules do not ask for it.
    return 1 + below(dice, n) if dice & 1 else 0

def known(dice):
    # An answer that must stand in the rules of the other one, or in half of all cases nothing.
    question = pick(list(CHOICES), mix2(dice, 1))
    @has-contest| return (question, below(mix2(dice, 2), CHOICES[question][0])) if dice & 1 else None
    @!has-contest| return (question, below(mix2(dice, 2), CHOICES[question])) if dice & 1 else None

def insert(rules, at, new, dice):
    # A new rule must not say the same as the next one that asks the same, else it would be no exception.
    question, answer, *when = new
    if answer == next((rule[1] for rule in rules[at:] if rule[0] == question), 0):
        @has-contest| answer = another(answer, CHOICES[question][0], dice)
        @!has-contest| answer = another(answer, CHOICES[question], dice)
    rules.insert(at, (question, answer, *when))
