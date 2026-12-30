step = 0

# Luck of this moment: it is new in each phase of each step.
moment = mix2(SEED, 0)

@when fields
near = {}  # the neighbours of each agent, and what its end of each link remembers

@when !fields
near = {}  # the neighbours of each agent

tokens = {}  # how many tokens each agent has

ground = {}  # how many tokens lie at the place of each agent

mind = {}  # the mind of each agent

parents = {}  # who the parents of each agent are

born = {}  # in which step each agent was born

bred = {}  # in which step an agent last had a child

gain = {}  # what each agent won in the last contest, less what it lost

taker = {}  # who won over each agent in the last contest, else itself

way = {}  # to which neighbour the tokens of each agent run

springs = []  # at whose places tokens come up

debts = []  # gifts to pay back: who, to whom, how many, in which step

reserve = 0  # tokens that have left the world, and may come back

def appear(me, n):
    # Somebody comes into the world with n tokens, still without links.
    @fields| near[me] = {}
    @!fields| near[me] = set()
    tokens[me] = n
    @+ground| ground[me] = 0
    @+born| born[me] = step
    @+gain| gain[me] = 0
    @+taker| taker[me] = me
    @+way| way[me] = None

def begin():
    # The founders stand on a ring. Each is linked with the next $ring_text.
    names = [mix2(SEED ^ 0xF0, k + 1) | 1 for k in range(FOUNDERS)]
    @uneven/+mind&rival| for k, me in enumerate(names):
    @!uneven&!+mind/!uneven&!rival| for me in names:
        @uneven| appear(me, TOKENS // FOUNDERS + (k < TOKENS % FOUNDERS))
        @!uneven| appear(me, TOKENS // FOUNDERS)
        @+parents| parents[me] = ()
        @+mind&!rival| mind[me] = $new_mind
        @+mind&rival| mind[me] = $new_rival if k % 2 else $new_mind
    @ring-simple{
    for me, other in zip(names, names[1:] + names[:1]):
        tie(me, other)
    @}
    @!ring-simple{
    for k, me in enumerate(names):
        for by in range(1, $ring_half + 1):
            other = names[(k + by) % FOUNDERS]
            @moved{
            dice = luck("start", k, by)
            @!always_moved{
            if unit(dice) < $moved:
                # It leads to somebody else, who is no neighbour yet. After 20 tries it stays.
                tries = [pick(names, mix2(dice, t + 1)) for t in range(20)]
                other = next((x for x in tries if x != me and x not in near[me]), other)
            @}
            @always_moved{
            # It leads to somebody else, who is no neighbour yet. After 20 tries it stays.
            tries = [pick(names, mix2(dice, t + 1)) for t in range(20)]
            other = next((x for x in tries if x != me and x not in near[me]), other)
            @}
            if other not in near[me]:
                tie(me, other)
            @}
            @!moved| tie(me, other)
    @}
    @+springs{
    for k in range($springs):
        springs.append(pick(names, luck("start", 1, k)))
    @}

def tie(a, b):
    # Links two agents.
    @!fields{
    near[a].add(b)
    near[b].add(a)
    @}
    @fields{
    for me, other in (a, b), (b, a):
        near[me][other] = {
            @+"held"| "held": 0,  # tokens of this end that the link holds
            @+"did"| "did": 0,  # what this end last did to the other one. 0: nothing yet
            @+"staked"| "staked": 0,  # what this end last staked at the other one
            @+"gave"| "gave": 1,  # what this end last gave: as if both had given, else nobody would ever begin
            @+"idle"| "idle": 0,  # since how many rounds nothing went over it
            @+"width"| "width": 1,  # how wide it is
            @+"heard"| "heard": [0] * $says,  # what the other one wrote last
        }
    @}

def cut(a, b):
    @held{
    # A link ends. What it held goes back to who paid it.
    tokens[a] += near[a][b]["held"]
    tokens[b] += near[b][a]["held"]
    @}
    @!held| # A link ends.
    @fields{
    del near[a][b]
    del near[b][a]
    @}
    @!fields{
    near[a].remove(b)
    near[b].remove(a)
    @}

def use(a, b):
    # Something went over this link.
    near[a][b]["idle"] = near[b][a]["idle"] = 0

def pair(a, b):
    # A link has the same name from both ends.
    return min(a, b), max(a, b)

def relatives(a, b):
    # Parents, children, brothers and sisters.
    return a in parents[b] or b in parents[a] or any(p in parents[b] for p in parents[a])

def link($link_args):
    # Makes a new link, if $link_if.
    if a == b or b in near[a]:
        @link_says| return False
        @!link_says| return
    @price{
    if tokens[payer] <= $price:
        @link_says| return False
        @!link_says| return
    @}
    @limited{
    for x in a, b:
        @most_links{
        if len(near[x]) >= $most_links:
            @link_says| return False
            @!link_says| return
        @}
        @room{
        @!price| has = tokens[x]
        @price&!price_to-other_end| has = tokens[x] - $price if x == payer else tokens[x]
        @price&price_to-other_end| has = tokens[x] - $price if x == payer else tokens[x] + $price
        @easy| if len(near[x]) >= has and x not in easy:
        @!easy| if len(near[x]) >= has:
            @link_says| return False
            @!link_says| return
        @}
    @}
    tie(a, b)
    @price{
    tokens[payer] -= $price
    @held&!third_payer| near[payer][b if payer == a else a]["held"] = $price
    @held&third_payer{
    if payer in (a, b):
        near[payer][b if payer == a else a]["held"] = $price
    else:
        <<owe_other|$price|payer|a>>
    @}
    @!held| <<owe|price_to|$price|payer|b if payer == a else a>>
    @}
    @link_says| return True

def link_instead($instead_args):
    # Makes a new link in place of the one between x and y. The old one only ends if the new one can be made.
    if y not in near[x]:
        return
    @!fields{
    cut(x, y)
    if <<link|payer|a|b|(x, y)>>:
        return
    tie(x, y)
    @}
    @fields{
    old = near[x][y], near[y][x]
    cut(x, y)
    if <<link|payer|a|b|(x, y)>>:
        return
    near[x][y], near[y][x] = old
    @held{
    tokens[x] -= old[0]["held"]
    tokens[y] -= old[1]["held"]
    @}
    @}

def has_room(a):
    # Whether it may have one more link.
    @most_links&room| return len(near[a]) < min($most_links, tokens[a])
    @most_links&!room| return len(near[a]) < $most_links
    @!most_links| return len(near[a]) < tokens[a]

def shuffled(who):
    # These agents in an order by chance.
    return sorted(who, key=lambda a: luck("order", a, 0))

def richest_first(who):
    return sorted(who, key=lambda a: (-tokens[a], luck("order", a, 0)))

def poorest_first(who):
    return sorted(who, key=lambda a: (tokens[a], luck("order", a, 0)))

def release():
    # Who has more links than tokens lets go of those whose two ends share a neighbour. If that is not enough, the
    # neighbour with the most room takes others over. So the network stays whole.
    crowded = [a for a in near if len(near[a]) > tokens[a]]
    for a in sorted(crowded, key=lambda a: luck("trim", a, 0)):
        order = least_used(a)
        for b in order:
            if len(near[a]) > tokens[a] and any(c in near[a] for c in near[b]):
                cut(a, b)
        if len(near[a]) <= tokens[a]:
            continue
        heir = max(near[a], key=lambda b: (tokens[b] - len(near[b]), b))
        for b in order:
            if len(near[a]) <= tokens[a] or len(near[heir]) >= tokens[heir]:
                break
            if b != heir and b in near[a]:
                <<instead|heir|heir|b|a|b>>

@when crowded-mind
def least_liked(a, each):
    @has-ends| # Its links, those its mind likes least first, then the longest unused.
    @has-ends| return sorted(near[a], key=lambda b: (each[a, b]["keep"], -near[a][b]["idle"], luck("trim", *pair(a, b))))
    @!has-ends| # Its links, those its mind likes least first.
    @!has-ends| return sorted(near[a], key=lambda b: (each[a, b]["keep"], luck("trim", *pair(a, b))))

def least_used(a):
    @has-ends| # Its links, the longest unused first, else by chance.
    @has-ends| return sorted(near[a], key=lambda b: (-near[a][b]["idle"], luck("trim", *pair(a, b))))
    @!has-ends| # Its links, in an order by chance.
    @!has-ends| return sorted(near[a], key=lambda b: luck("trim", *pair(a, b)))

def trim():
    # Nobody keeps more links than it may have.
    @hand| release()
    @trim_all{
    @crowded-mind| each = look_around()
    @trim_turns-together| gone = set()
    @trim_turns-together| for a in near:
    @!trim_turns-together| for a in <<turns|trim_turns>>:
        @easy/!room| many = len(near[a]) - $most_links
        @!easy&room&most_links| many = len(near[a]) - min($most_links, tokens[a])
        @!easy&room&!most_links| many = len(near[a]) - tokens[a]
        if many > 0:
            @trim_turns-together&!crowded-mind| gone.update(pair(a, b) for b in least_used(a)[:many])
            @trim_turns-together&crowded-mind| gone.update(pair(a, b) for b in least_liked(a, each)[:many])
            @!trim_turns-together{
            @!crowded-mind| for b in least_used(a)[:many]:
            @crowded-mind| for b in least_liked(a, each)[:many]:
                cut(a, b)
            @}
    @trim_turns-together{
    for a, b in gone:
        cut(a, b)
    @}
    @}
