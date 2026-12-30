@when contest-moves
def contest():
    @loses_something| # At each link both make a move of a small game. Who loses owes one token.
    @!loses_something| # At each link both make a move of a small game. Nobody pays for it.
    @loss_counts| each = look_around()
    @talk&!loss_counts| look_around()  # they only write to each other
    @+had| had = dict(tokens)
    @+taken| taken = {}  # who lost, and to whom
    @loss_counts{
    for a in near:
        @loses_something/+taken{
        lost = [b for b in near[a] if (each[b, a]["move"], each[a, b]["move"]) in BEATS]
        # Who owes more than it has pays only some, by luck.
        lost = sorted(lost, key=lambda b: luck("win", a, b))[:had[a]]
        @}
        @loses_something| tokens[a] -= len(lost)
        @lost_to-winner{
        for b in lost:
            tokens[b] += 1
        @}
        @!lost_to-winner&!lost_to-back| <<owe|lost_to|len(lost)|a|0>>
        @+taken{
        if lost:
            taken[a] = lost[0]
        @}
        @+"did"/+"idle"{
        for b in near[a]:
            @+"did"| near[a][b]["did"] = each[a, b]["move"] + 1
            @+"idle"{
            mine, its = each[a, b]["move"], each[b, a]["move"]
            if (mine, its) in BEATS or (its, mine) in BEATS:
                near[a][b]["idle"] = 0  # after a draw nothing went over it
            @}
        @}
    @}
    <<aftermath>>

@when contest-links
def contest():
    # At each link both stake tokens. Who stakes less loses$pays_nothing.
    @loss_counts{
    @contest-own| own = look_inside()
    each = look_around()
    @}
    @!loss_counts&talk| look_around()  # they only write to each other
    @+had| had = dict(tokens)
    @loss_counts| put = stakes($stake_args)
    @+taken| taken = {}  # who lost, and to whom most
    @loses_something/+taken{
    for a in near:
        @winner-larger| lost = [b for b in near[a] if 0 < put[a][b] < put[b][a]]
        @winner-lottery| lost = [b for b in near[a] if put[a][b] > 0 and loses(a, b, put)]
        @loses_something&!lost_to-winner{
        n = sum(put[a][b] for b in lost)
        tokens[a] -= n
        <<owe|lost_to|n|a|0>>
        @}
        @lost_to-winner{
        for b in lost:
            tokens[a] -= put[a][b]
            tokens[b] += put[a][b]
        @}
        @+taken{
        if lost:
            taken[a] = min(lost, key=lambda b: (-put[a][b], luck("win", a, b)))
        @}
    @}
    @+"staked"/+"did"/+"idle"| remember(put)
    <<aftermath>>

def loses(a, b, put):
    # A lottery: who staked twice as much wins twice as often. Both ends ask with the same luck.
    if put[b][a] == 0:
        return False
    first, second = pair(a, b)
    first_wins = unit(luck("win", first, second)) * (put[a][b] + put[b][a]) < put[first][second]
    return first_wins != (a == first)

@when contest-places
def contest():
    # Everybody stakes tokens at home and at its neighbours. Who wins a place gets what was staked there.
    @contest-own| own = look_inside()
    each = look_around()
    @+had| had = dict(tokens)
    put = stakes($stake_args)
    @+taken| taken = {}  # which places were won, and by whom
    for place in near:
        claims = {a: put[a][place] for a in near[place] if put[a][place] > 0}
        if not claims:
            continue  # nobody else wants it
        claims[place] = put[place][place]
        @winner_counts{
        @decides| winner, winners = decide($decide_args)
        @!decides&home_weight{
        worth = {**claims, place: claims[place] * $home_weight}
        winner = max(claims, key=lambda a: (worth[a], -luck("win", place, a)))
        @}
        @!decides&!home_weight| winner = max(claims, key=lambda a: (claims[a], -luck("win", place, a)))
        @}
        @+taken{
        if winner != place:
            taken[place] = winner
        @}
        @lost_to-winner{
        for a, n in claims.items():
            tokens[a] -= n
            tokens[place] += n
        @}
        @!lost_to-winner&!decides&!loses_something{
        if winner != place:
            tokens[winner] -= claims[winner]
            tokens[place] += claims[winner]
        @}
        @decides&!lost_to-winner&!loses_something{
        for a in winners:
            tokens[a] -= claims[a]
            tokens[place] += claims[a]
        @}
        @loses_something&!lost_to-winner{
        @lost_owed| lost = 0
        for a, n in claims.items():
            tokens[a] -= n
            @decides| if a in winners:
            @!decides| if a == winner:
                tokens[place] += n
            @lost_owed{
            else:
                lost += n
            @}
        <<owe|lost_to|lost|place|0>>
        @}
    @+"staked"/+"did"/+"idle"| remember(put)
    <<aftermath>>

@when contest-pot
def contest():
    # Each staked token lifts one from the ground. All around a place share the pot evenly, whoever staked.
    @contest-own| own = look_inside()
    each = look_around()
    @+had| had = dict(tokens)
    put = stakes($stake_args)
    for place in near:
        beside = [place, *near[place]]
        pot = sum(put[a][place] for a in beside)
        for a in beside:
            tokens[a] -= put[a][place]
        @to_ground{
        lifted = min(pot, ground[place])
        ground[place] -= lifted
        for a, n in evenly(pot + lifted, beside, lambda a: luck("settle", place, a)).items():
            tokens[a] += n
        @}
        @!to_ground{
        for a, n in evenly(pot, beside, lambda a: luck("settle", place, a)).items():
            tokens[a] += n
        @}
    @+"staked"/+"did"/+"idle"| remember(put)
    @+gain{
    for a in near:
        gain[a] = tokens[a] - had[a]
    @}

@when single_stakes
def stakes($stake_args):
    # Who stakes how much where. Its own name stands for its home.
    put = {}
    for a in near:
        @bound| free = max(tokens[a] - len(near[a]), 0)  # one token for each link cannot be staked
        @!bound| free = tokens[a]
        put[a] = dict.fromkeys([a, *near[a]], 0)
        likes = {b: each[a, b]["stake"] for b in near[a]}
        @stake-home| likes[a] = own[a]["home"]
        @split-any/split-either{
        likes = {b: weight for b, weight in likes.items() if weight > 0}
        if not likes:
            likes = dict.fromkeys(put[a], 1)  # who likes nothing likes all alike
        @}
        @split-even| best = [b for b, weight in likes.items() if weight > 0]
        @split-best| best = [b for b, weight in likes.items() if weight == max(likes.values()) > 0]
        @split-either{
        if own[a]["spread"] <= 0:
            # All on the one it likes most.
            likes = {max(likes, key=lambda b: (likes[b], -luck("stake", a, b))): 1}
        @}
        @keep_home{
        loose = free - min(ceil($keep_home * free), free)  # the rest stays at home in any case
        @split-any/split-either| put[a].update(portions(loose, likes, lambda b: luck("stake", a, b)))
        @split-even/split-best| put[a].update(evenly(loose, best, lambda b: luck("stake", a, b)))
        @}
        @!keep_home{
        @split-any/split-either| put[a].update(portions(free, likes, lambda b: luck("stake", a, b)))
        @split-even/split-best| put[a].update(evenly(free, best, lambda b: luck("stake", a, b)))
        @}
        @contest-places&!full| put[a][a] += free - sum(put[a].values())  # all that is not staked elsewhere counts at home
    return put

@when !single_stakes
def stakes($stake_args):
    @split-poorest_first| # Everybody puts one token down in turn, the poorest first, and sees the game as it stands. Each goes where
    @split-richest_first| # Everybody puts one token down in turn, the richest first, and sees the game as it stands. Each goes where
    # an agent likes it most, divided by one more than what it has there already, but not where it leads alone.
    @split-poorest_first| order = sorted(near, key=lambda a: (tokens[a], luck("order", a, 0)))
    @split-richest_first| order = sorted(near, key=lambda a: (-tokens[a], luck("order", a, 0)))
    put, likes, left = {}, {}, {}
    for a in near:
        put[a] = dict.fromkeys([a, *near[a]], 0)
        likes[a] = {b: each[a, b]["stake"] for b in near[a] if each[a, b]["stake"] > 0}
        if own[a]["home"] > 0:
            likes[a][a] = own[a]["home"]
        @bound| left[a] = max(tokens[a] - len(near[a]), 0)  # one token for each link cannot be staked
        @!bound| left[a] = tokens[a]
        @keep_home{
        put[a][a] = min(ceil($keep_home * left[a]), left[a])  # this much stays at home in any case
        left[a] -= put[a][a]
        @}
    waiting = set()  # who leads wherever it likes
    while any(left[a] > 0 and a not in waiting for a in order):
        for a in [a for a in order if left[a] > 0 and a not in waiting]:
            spots = [b for b in likes[a] if not leads(a, b, put)]
            if spots:
                best = max(spots, key=lambda b: (likes[a][b] / (put[a][b] + 1), luck("stake", a, b)))
                put[a][best] += 1
                left[a] -= 1
            else:
                waiting.add(a)
        waiting = {a for a in waiting if all(leads(a, b, put) for b in likes[a])}
    @contest-places{
    for a in near:
        put[a][a] += left[a]  # what is never put down counts at home too
    @}
    return put

@when contest-links
def leads(a, b, put):
    # Whether it has more on this link than the other one. At home it meets nobody.
    return a != b and put[a][b] > put[b][a]

@when !contest-links
def leads(a, place, put):
    # Whether it has more at this place than anybody else.
    @home_weight{
    def worth(b):
        return put[b][place] * ($home_weight if b == place else 1)

    others = [b for b in [place, *near[place]] if b != a]
    return worth(a) > 0 and all(worth(a) > worth(b) for b in others)
    @}
    @!home_weight{
    others = [b for b in [place, *near[place]] if b != a]
    return put[a][place] > 0 and all(put[a][place] > put[b][place] for b in others)
    @}

def remember(put):
    # Each end of a link remembers what it staked.
    @+"did"&!contest-links&home_weight{
    most = {a: max([put[a][a] * $home_weight, *(put[b][a] for b in near[a])]) for a in near}
    @}
    @+"did"&!contest-links&!home_weight{
    most = {a: max([put[a][a], *(put[b][a] for b in near[a])]) for a in near}
    @}
    for a in near:
        for b in near[a]:
            @+"staked"| near[a][b]["staked"] = put[a][b]
            @+"did"{
            # 1: nothing, 2: something, 3: something, and nobody staked more there.
            @contest-links| near[a][b]["did"] = 1 if put[a][b] == 0 else 2 if put[a][b] < put[b][a] else 3
            @!contest-links| near[a][b]["did"] = 1 if put[a][b] == 0 else 2 if put[a][b] < most[b] else 3
            @}
            @+"idle"{
            if put[a][b] > 0 or put[b][a] > 0:
                near[a][b]["idle"] = 0
            @}

@when !union
def decide($decide_args):
    @!sides| # Who wins a place, and whose stakes stay there.
    @sides| # Who wins a place, and whose stakes stay there. Stakes of one side count together.
    <<strongest>>
    @sides{
    winners = [a for a in claims if side[a] == strongest]
    @}
    @!sides| return strongest, [strongest]
    @sides{
    if place in winners:
        return place, winners
    return largest(place, claims, winners), winners
    @}

@when union
def decide($decide_args):
    @!sides| # Who wins a place, and whose stakes stay there.
    @sides| # Who wins a place, and whose stakes stay there. Stakes of one side count together.
    <<strongest>>
    # Those who join against the strongest one.
    @sides| joined = [a for a in claims if a != place and side[a] != strongest and each[a, place]["join"] > 0]
    @!sides| joined = [a for a in claims if a not in (place, strongest) and each[a, place]["join"] > 0]
    @union-tokens| if sum(claims[a] for a in joined) > worth[strongest]:
    @union-heads| if len(joined) > 1:
        return largest(place, claims, joined), joined
    @!sides| return strongest, [strongest]
    @sides{
    winners = [a for a in claims if side[a] == strongest]
    if place in winners:
        return place, winners
    return largest(place, claims, winners), winners
    @}

def largest(place, claims, who):
    return max(who, key=lambda a: (claims[a], -luck("win", place, a)))

@when side-same_mind
def sides(claims):
    # Who has the same mind is on one side. The smallest name stands for it.
    return {a: min(b for b in claims if mind[b] is mind[a]) for a in claims}

@when side-relatives
def sides(claims):
    # Relatives, and relatives of relatives, are on one side. The smallest name stands for it.
    side = {}
    for first in sorted(claims):
        if first not in side:
            side[first] = first
            found = [first]
            for a in found:  # this list grows meanwhile
                for b in claims:
                    if b not in side and relatives(a, b):
                        side[b] = first
                        found.append(b)
    return side

@when side-mind
def sides(place, claims, each):
    # Who stakes tokens here says whether they count for the one who lives here.
    return {a: place if a != place and each[a, place]["side"] > 0 else a for a in claims}

def minds_move_in(taken):
    @always_moves_in{
    # Who lost goes on with a copy of the winner's mind, as it was before.
    mind.update({a: <<copy|mind[b]|luck("copy", a, b)>> for a, b in taken.items()})
    @}
    @!always_moves_in{
    # Who lost may go on with a copy of the winner's mind, as it was before.
    moves = {a: b for a, b in taken.items() if unit(luck("moves_in", a, b)) < $moves_in}
    mind.update({a: <<copy|mind[b]|luck("copy", a, b)>> for a, b in moves.items()})
    @}

@when contest-moves
# Which move beats which one.
BEATS = $beats

@partial aftermath
@+taker{
for a in near:
    taker[a] = taken.get(a, a)
@}
@+mind&moves_in| minds_move_in(taken)
@+gain{
for a in near:
    gain[a] = tokens[a] - had[a]
@}

@partial strongest
@sides&!side-mind| side = sides(claims)
@side-mind| side = sides(place, claims, each)
@sides&winner-larger{
worth = Counter()
for a, n in claims.items():
    @home_weight| worth[side[a]] += n * ($home_weight if a == place else 1)
    @!home_weight| worth[side[a]] += n
@}
@!sides/winner-lottery{
@home_weight| worth = {**claims, place: claims[place] * $home_weight}
@!home_weight| worth = claims
@}
@winner-larger| strongest = max(worth, key=lambda a: (worth[a], -luck("win", place, a)))
@winner-lottery{
# One token is drawn out of all.
ticket = unit(luck("win", place, 0)) * sum(worth.values())
for strongest in sorted(a for a in claims if claims[a] > 0):
    ticket -= worth[strongest]
    if ticket < 0:
        break
@sides| strongest = side[strongest]
@}
