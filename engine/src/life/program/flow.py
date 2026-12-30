def find_ways():
    # Who has lost its way out takes one of its links by chance, if it can one whose tokens do not run to it.
    @!self| lost = [a for a in near if way[a] not in near[a]]
    @self| lost = [a for a in near if way[a] != a and way[a] not in near[a]]  # who sends to itself is a lake
    for a in lost:
        way[a] = None
    for a in sorted(lost, key=lambda a: luck("way", a, 0)):
        @self| ways = [*near[a], a] if near[a] else []
        @self| way[a] = min(ways, key=lambda b: (way[b] == a, luck("way", a, b)), default=None)
        @!self| way[a] = min(near[a], key=lambda b: (way[b] == a, luck("way", a, b)), default=None)

@when !flow-shares
def ways_from($way_args):
    @flow-poorest&must| # To its neighbours, the poorest first.
    @flow-poorest&!must| # To neighbours that are poorer by two at least, the poorest first.
    @flow-richest| # To its neighbours, the richest first.
    @flow-chance&must| # To its neighbours.
    @flow-chance&!must| # To neighbours that are poorer by two at least.
    @flow-river&must| # Its way out, if it has any link.
    @flow-river&!must| # Its way out, if somebody lives there who is poorer by two at least.
    @self| # It is one of them itself.
    @uphill&!self| ways = near[a]
    @uphill&self| ways = [*near[a], a]
    @!uphill&!self| ways = [b for b in near[a] if before[a] - before[b] >= 2]
    @!uphill&self| ways = [b for b in near[a] if before[a] - before[b] >= 2] + [a]
    @flow-poorest| return sorted(ways, key=lambda b: (before[b], luck("flow", a, b)))
    @flow-richest| return sorted(ways, key=lambda b: (-before[b], luck("flow", a, b)))
    @flow-chance| return sorted(ways)
    @flow-river| return [b for b in ways if b == way[a]]

@when flow-poorer
def ways_from(a, before):
    @veins| # To all poorer neighbours$by_two. Each weighs by how much poorer it is and how wide the link is.
    @!veins| # To all poorer neighbours$by_two. Each weighs by how much poorer it is.
    ways = {}
    for b in sorted(near[a]):
        if before[a] - before[b] >= $least_gap:
            @veins| ways[b] = (before[a] - before[b]) * near[a][b]["width"]
            @!veins| ways[b] = before[a] - before[b]
    @must{
    if len(ways) < 2:
        # Without a choice among poorer ones it sends to the poorest there is. Nothing has a weight then.
        @self| order = sorted([*near[a], a], key=lambda b: (before[b], luck("flow", a, b)))
        @!self| order = sorted(near[a], key=lambda b: (before[b], luck("flow", a, b)))
        return dict.fromkeys(order, 0)
    @}
    return ways

@when flow-mind&self
def ways_from(a, own, each):
    # To the neighbours its mind likes, and to itself as gladly as it keeps tokens. How much it likes them is a weight, as a
    # whole number$and_width.
    likes = {b: each[a, b]["run"] for b in near[a]} | {a: own[a]["hold"]}
    ways = {}
    for b in sorted(likes):
        if likes[b] > 0:
            ways[b] = max(int(min(likes[b], 1e6) * 65536), 1)
            @veins{
            if b != a:
                ways[b] *= near[a][b]["width"]
            @}
    @must{
    if not ways:
        # Who likes nobody sends to the one it dislikes least. Nothing has a weight then.
        order = sorted(likes, key=lambda b: (-likes[b], luck("flow", a, b)))
        return dict.fromkeys(order, 0)
    @}
    return ways

@partial without_itself
@there{
there = {b: n for b, n in $all_ways.items() if b != a}  # its neighbours, without itself
if not there:
    continue
@}

@when flow-mind&!self
def ways_from(a, each):
    # To the neighbours its mind likes. Each weighs by how much it is liked, as a whole number$and_width.
    ways = {}
    for b in sorted(near[a]):
        likes = each[a, b]["run"]
        if likes > 0:
            @veins| ways[b] = max(int(min(likes, 1e6) * 65536), 1) * near[a][b]["width"]
            @!veins| ways[b] = max(int(min(likes, 1e6) * 65536), 1)
    @must{
    if not ways:
        # Who likes nobody sends to the one it dislikes least. Nothing has a weight then.
        order = sorted(near[a], key=lambda b: (-each[a, b]["run"], luck("flow", a, b)))
        return dict.fromkeys(order, 0)
    @}
    return ways

@partial minds_steer
@flow_own| own = look_inside()
@flow-mind| each = look_around()
@sends&!flow-mind&talk| look_around()  # they only write to each other

@when flow-chance&far
def next_way(a, ways, came, hop):
    # One of them by chance, and back only where there is no other way.
    others = [b for b in ways if b != came] or ways
    dice = luck("flow", a, mix2(came, hop))
    return others[-1 - (dice * len(others) >> 64)]

@when flow-chance&!far
def next_way(a, ways):
    # One of them by chance.
    dice = luck("flow", a, mix2(0, 0))
    return ways[-1 - (dice * len(ways) >> 64)]

@when !flow-chance&far
def next_way(ways, came):
    # The first one, and back only where there is no other way.
    return next((b for b in ways if b != came), next(iter(ways)))

@when far
def shares(n, a, ways, came, hop):
    # How many of n tokens go over each way. All weights stand side by side on a line, and tokens fall on it at even
    # distances, the first one by chance. They go back only where there is no other way.
    weights = {b: weight for b, weight in ways.items() if b != came} or ways
    total = sum(weights.values())
    @must{
    if total == 0:
        return {next(iter(weights)): n}
    @}
    shift = luck("flow", a, mix2(came, hop)) * total >> 64
    parts, upto, done = {}, 0, 0
    for b, weight in weights.items():
        upto += weight
        fallen = (n * upto + shift) // total
        if fallen > done:
            parts[b] = fallen - done
        done = fallen
    return parts

@when !far
def shares(n, a, ways):
    # How many of n tokens go over each way. All weights stand side by side on a line, and tokens fall on it at even
    # distances, the first one by chance.
    total = sum(ways.values())
    shift = luck("flow", a, mix2(0, 0)) * total >> 64
    parts, upto, done = {}, 0, 0
    for b, weight in ways.items():
        upto += weight
        fallen = (n * upto + shift) // total
        if fallen > done:
            parts[b] = fallen - done
        done = fallen
    return parts

@when !far&!flow-shares
def flow():
    @flow_turns-together| # Tokens run along links. Everybody sends at once, by what was there before.
    @!flow_turns-together| # Tokens run along links. One after another sends, by what is there when its turn comes.
    @flow-river| find_ways()
    <<minds_steer>>
    @flow_turns-together| before = dict($pool)
    @!flow_turns-together| before = $pool
    @veins| crossed = set()
    @flow_turns-together| for a in near:
    @!flow_turns-together| for a in <<turns|flow_turns>>:
        ways = ways_from($way_args)
        @sends| send = share(own[a]["send"], own[a]["hold"])  # which part of its tokens it lets go
        @must| if ways and before[a] > 0:
        @!must| if ways and before[a] > 1:
            @flow-chance| b = next_way(a, ways)
            @!flow-chance| b = ways[0]
            @self{
            if b == a:
                continue  # it keeps them
            @}
            @flow-plain{
            $pool[a] -= 1
            $pool[b] += 1
            @}
            @!flow-plain{
            n = min($amount, before[a]$last_one)
            @may_keep{
            if n == 0:
                continue
            @}
            $pool[a] -= n
            $pool[b] += n
            @}
            @+"idle"| use(a, b)
            @veins| crossed.add(pair(a, b))
    @veins| fit_veins(crossed)

@when !far&flow-shares
def flow():
    @flow_turns-together| # Tokens run along links. Everybody sends at once, by what was there before.
    @!flow_turns-together| # Tokens run along links. One after another sends, by what is there when its turn comes.
    <<minds_steer>>
    @flow_turns-together| before = dict($pool)
    @!flow_turns-together| before = $pool
    @veins| crossed = set()
    @flow_turns-together| for a in near:
    @!flow_turns-together| for a in <<turns|flow_turns>>:
        ways = ways_from($way_args)
        @sends| send = share(own[a]["send"], own[a]["hold"])  # which part of its tokens it lets go
        @must| if not ways or before[a] == 0:
        @!must| if not ways or before[a] < 2:
            continue
        @must{
        if any(ways.values()):
            <<without_itself>>
            @gaps| gaps = sum($gap for b in $here)  # $gaps_are
            @plain_weights| plain = sum(n // near[a][b]["width"] for b, n in $here.items())  # without how wide the links are
            most = $amount_all
            parts = shares(min(most, before[a]), a, ways)
        else:
            b = next(iter(ways))
            @self{
            if b == a:
                continue  # it keeps them
            @}
            parts = {b: min($amount, before[a])}
        @}
        @!must{
        <<without_itself>>
        @gaps| gaps = sum($gap for b in $here)  # $gaps_are
        @plain_weights| plain = sum(n // near[a][b]["width"] for b, n in $here.items())  # without how wide the links are
        most = $amount_all
        parts = shares(min(most, before[a] - 1), a, ways)
        @}
        for b, n in parts.items():
            @self{
            if b == a:
                continue  # these stay
            @}
            $pool[a] -= n
            $pool[b] += n
            @+"idle"| use(a, b)
            @veins| crossed.add(pair(a, b))
    @veins| fit_veins(crossed)

@when far&flow_turns-together
def flow():
    # Tokens run along links, up to $reach of them. Everybody sends at once, and all go by what was there before.
    @flow-river| find_ways()
    <<minds_steer>>
    before = dict($pool)
    @veins| crossed = set()
    ways = {a: ways_from($way_args) for a in near}
    runs = Counter()  # how many run over each link, from the first agent to the second
    for a in near:
        <<set_out>>
    <<run_on>>
    @veins| fit_veins(crossed)

@when far&!flow_turns-together
def flow():
    # Tokens run along links, up to $reach of them. One after another sends, and they run on by what is there at that moment.
    @flow-river| find_ways()
    <<minds_steer>>
    before = $pool
    @veins| crossed = set()
    for a in <<turns|flow_turns>>:
        ways = {a: ways_from($way_args)}
        runs = Counter()  # how many run over each link, from the first agent to the second
        <<set_out>>
        <<run_on>>
    @veins| fit_veins(crossed)

@partial set_out
@sends| send = share(own[a]["send"], own[a]["hold"])  # which part of its tokens it lets go
@must| if ways[a] and before[a] > 0:
@!must| if ways[a] and before[a] > 1:
    @!flow-shares{
    b = next_way($first_way)
    @self{
    if b == a:
        continue  # it keeps them
    @}
    @flow-plain| runs[a, b] = 1
    @!flow-plain&!may_keep| runs[a, b] = min($amount, before[a]$last_one)
    @may_keep{
    n = min($amount, before[a]$last_one)
    if n > 0:
        runs[a, b] = n
    @}
    @}
    @flow-shares&must{
    if any(ways[a].values()):
        <<without_itself>>
        @gaps| gaps = sum($gap for b in $here)  # $gaps_are
        @plain_weights| plain = sum(n // near[a][b]["width"] for b, n in $here.items())  # without how wide the links are
        most = $amount_all
        parts = shares(min(most, before[a]), a, ways[a], 0, 0)
    else:
        b = next_way($first_way)
        @self{
        if b == a:
            continue  # it keeps them
        @}
        parts = {b: min($amount, before[a])}
    for b, n in parts.items():
        runs[a, b] = n
    @}
    @flow-shares&!must{
    <<without_itself>>
    @gaps| gaps = sum($gap for b in $here)  # $gaps_are
    @plain_weights| plain = sum(n // near[a][b]["width"] for b, n in $here.items())  # without how wide the links are
    most = $amount_all
    for b, n in shares(min(most, before[a] - 1), a, ways[a], 0, 0).items():
        runs[a, b] = n
    @}

@partial run_on
@self| runs = Counter({(a, b): n for (a, b), n in runs.items() if a != b})  # what somebody sends to itself stays
for (a, b), n in runs.items():
    $pool[a] -= n
for hop in range(1, $reach + 1):
    onward = Counter()
    @!flow_turns-together| ways = {a: ways_from($way_args) for a in {b for a, b in runs}}
    for (a, b), n in runs.items():
        @+"idle"| use(a, b)
        @veins| crossed.add(pair(a, b))
        if hop == $reach or not ways[b]:
            $pool[b] += n
            continue
        @toll{
        stay = some_of(n, $toll, luck("toll", b, mix2(a, hop)))  # as a toll
        $pool[b] += stay
        if n == stay:
            continue
        @}
        @!flow-shares| onward[b, next_way($onward_way)] += n$less_toll
        @flow-shares{
        for c, part in shares(n$less_toll, b, ways[b], a, hop).items():
            onward[b, c] += part
        @}
    @!self| runs = onward
    @self{
    for (a, b), n in onward.items():
        if a == b:
            $pool[a] += n  # they end here
    runs = Counter({(a, b): n for (a, b), n in onward.items() if a != b})
    @}

def fit_veins(crossed):
    # Links over which something ran widen by one, all others narrow by one.
    for a in near:
        for b in near[a]:
            wide = near[a][b]["width"]
            near[a][b]["width"] = min(wide + 1, 255) if pair(a, b) in crossed else max(wide - 1, 1)
