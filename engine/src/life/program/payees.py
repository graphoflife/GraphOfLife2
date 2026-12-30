owed = []  # tokens on their way: who gets them, how many, and who had them

pots = Counter()  # tokens on their way that are dealt out together

graves = {}  # who was beside those who just died

def settle():
    # All tokens that are on their way arrive at once. Everybody is seen as it was before.
    parts = []
    @+owed{
    @liked_first| owed.sort(key=lambda due: due[0] is not to_liked)  # minds speak before anything falls to the ground
    for payee, *what in owed:
        parts += payee(*what)
    owed.clear()
    @}
    @+pots{
    for payee, n in pots.items():
        parts += payee(n)
    pots.clear()
    @}
    for a, n in parts:
        tokens[a] += n
    @+graves| graves.clear()

def evenly(n, who, ticket):
    # Shares out n tokens. What does not divide goes to the lowest tickets.
    return {a: n // len(who) + (k < n % len(who)) for k, a in enumerate(sorted(who, key=ticket))}

def deal(n, who, salt):
    return evenly(n, who, lambda a: mix2(luck("settle", salt, a), 0)).items()

def scatter(n, salt):
    # Each token goes to somebody drawn by chance. If there are very many, most of them are shared out evenly.
    names = sorted(near)
    each = max(n // len(names) - 4, 0)
    parts = [(a, each) for a in names]
    for k in range(n - each * len(names)):
        parts.append((pick(names, luck("settle", mix2(salt, 10), k)), 1))
    return parts

def fill(n, who, salt):
    # The poorest are filled up to one level, as far as the tokens reach.
    line = sorted((tokens[a], luck("settle", 12 ^ salt, a), a) for a in who)
    some = total = 0
    while some < len(line) and line[some][0] * some - total <= n:
        total += line[some][0]
        some += 1
    level, rest = divmod(n + total, some)
    order = sorted((ticket, had, a) for had, ticket, a in line[:some])
    return [(a, level - had + (k < rest)) for k, (ticket, had, a) in enumerate(order)]

@when graves
def around(a):
    # The neighbours of an agent, or those who live of the neighbours that a dead one had.
    return near[a] if a in near else [b for b in graves[a] if b in near]

@when !graves
def around(a):
    return near[a]

def to_reserve(n):
    # They leave the world.
    global reserve
    reserve += n
    return []

def to_poorest(n):
    return fill(n, near, 0)

def to_anybody(n):
    return scatter(n, 4)

def to_by_wealth(n):
    # Who has twice as many tokens is drawn twice as often.
    names = sorted(near)
    upto = list(accumulate(tokens[a] for a in names))
    if upto[-1] == 0:
        return scatter(n, 11)
    return [(names[bisect(upto, (luck("settle", 11, k) * upto[-1]) >> 64)], 1) for k in range(n)]

def to_newborns(n):
    @has-births{
    # Those born since the last step share them. If there are none: anybody.
    who = [a for a in near if step - born[a] <= 1 and parents[a]]
    return deal(n, who, 1) if who else scatter(n, 1)
    @}
    @!has-births{
    # Nobody is born here, so they go to anybody.
    return scatter(n, 1)
    @}

def to_parents(n):
    @has-births{
    # Those who had a child since the last step share them. If there are none: anybody.
    who = [a for a in near if a in bred and step - bred[a] <= 1]
    return deal(n, who, 2) if who else scatter(n, 2)
    @}
    @!has-births{
    # Nobody has a child here, so they go to anybody.
    return scatter(n, 2)
    @}

def to_not_parents(n):
    @has-births{
    # Those who had no child since the last step share them. If there are none: anybody.
    who = [a for a in near if a not in bred or step - bred[a] > 1]
    return deal(n, who, 3) if who else scatter(n, 3)
    @}
    @!has-births{
    # Nobody has a child here, so all share them.
    return deal(n, near, 3)
    @}

def to_springs(n):
    # The springs share them. Two may stand at one place, and then each draws its own ticket.
    @homeless| holes = [a for a in springs if a]
    @homeless| if not holes:
        @homeless| return scatter(n, 5)  # their places are gone, and they come up elsewhere in the next step
    @!homeless| holes = springs
    tickets = [(mix2(luck("settle", 5, a), holes[:k].count(a)), a) for k, a in enumerate(holes)]
    return [(a, n // len(holes) + (k < n % len(holes))) for k, (ticket, a) in enumerate(sorted(tickets))]

def to_other_end($n_other):
    @other_dies{
    if other not in near:
        return scatter(n, mix2(7, giver))
    @}
    return [(other, n)]

def to_ground(n, giver):
    # They fall where they were. If the place is gone, they fall where its neighbours are.
    @graves{
    if giver in near:
        ground[giver] += n
    else:
        @+reserve{
        if not around(giver):
            return to_reserve(n)
        @}
        for a, part in deal(n, around(giver), 6):
            ground[a] += part
    @}
    @!graves| ground[giver] += n
    return []

def to_neighbours(n, giver$other_param):
    who = around(giver)
    return deal(n, who, mix2(8, $giver_other)) if who else scatter(n, mix2(7, giver))

def to_poorest_neighbour(n, giver):
    who = around(giver)
    return fill(n, who, giver) if who else scatter(n, mix2(7, giver))

def to_liked(n, giver):
    # Who had them says how much each neighbour gets. If it likes nobody, all neighbours share them.
    who = around(giver)
    @wills{
    if giver in near:
        likes = {b: $about_giver["gift"] for b in who}
    else:
        likes = {b: graves[giver][b] for b in who}
    likes = {b: weight for b, weight in likes.items() if weight > 0}
    @}
    @!wills| likes = {b: $about_giver["gift"] for b in who if $about_giver["gift"] > 0}
    if likes:
        return portions(n, likes, lambda b: luck("settle", mix2(13, giver), b)).items()
    return deal(n, who, mix2(8, giver)) if who else scatter(n, mix2(7, giver))

def to_children(n, giver):
    # The living children share them. If there are none: the neighbours.
    who = [a for a in near if giver in parents[a]] or around(giver)
    return deal(n, who, mix2(8, giver)) if who else scatter(n, mix2(7, giver))

def to_not_relatives(n, giver):
    # Neighbours who are no relatives share them. If nobody else is near, each goes to anybody who is no relative.
    who = [a for a in around(giver) if not relatives(giver, a)]
    if who:
        return deal(n, who, mix2(8, giver))
    names, parts = sorted(near), []
    for k in range(n):
        tries = (pick(names, luck("settle", mix2(9, giver), k << 8 | t)) for t in range(32))
        one = next((a for a in tries if a != giver and not relatives(giver, a)), None)
        if one:
            parts.append((one, 1))
        @+reserve{
        else:
            to_reserve(1)
        @}
    return parts

def new_springs():
    # A spring whose place is gone comes up at another place.
    if not near:
        return  # nobody is left
    for k in range(springs.count(None)):
        dice = luck("settle", 99, k)
        springs[springs.index(None)] = min(near, key=lambda a: mix2(dice, a))
