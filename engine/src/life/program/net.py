# The layers of a $a_net: how many numbers come in, how many units it has, and the number of its first weight.
$LAYERS = [$layers]

# The numbers of the weights of each unit: their luck hangs on them. Eight units stand side by side.
$ROWS = {
    (layer, unit): [first + (unit // 8 * inputs + k) * 8 + unit % 8 for k in range(inputs)]
    for layer, (inputs, units, first) in enumerate($LAYERS)
    for unit in range(units)
}

def $new_net(dice):
    # A mind drawn by chance.
    @whole| return $Net({row: [below(mix2(dice, k), $levels) - $most for k in numbers] for row, numbers in $ROWS.items()})
    @real{
    return $Net({
        row: [single(bell(mix2(dice, k)) * usual(len(numbers))) for k in numbers] for row, numbers in $ROWS.items()
    })
    @}

# Its outputs for questions about itself.
$OWN_UNITS = $own_units

# Its outputs for questions about another one.
$OTHER_UNITS = $other_units

class $Net:
    # A mind: a neural net$with_what. Each unit has a list of weights, one for each number that comes in.
    @rules| looks = ()  # it has no rules that others could know

    def __init__(self, weights):
        self.weights = weights

    @+.itself{
    def itself(self, me):
        # About itself it sees nobody else.
        @heard{
        @whole| heard = [sign(sum(x)) for x in zip(*(near[me][b]["heard"] for b in near[me]))] or [0] * $says
        @real{
        sums = [sum(x) for x in zip(*(near[me][b]["heard"] for b in near[me]))] or [0] * $says
        heard = [int(x / max(len(near[me]), 1)) / 64 for x in sums]
        @}
        @}
        x = self.think($itself_sees)
        @!shows| return {question: self.unit($last, unit, x) for question, unit in $OWN_UNITS.items()}
        @shows{
        answers = {question: self.unit($last, unit, x) for question, unit in $OWN_UNITS.items()}
        answers["sign"] = 1 if self.unit($last, 8, x) > 0 else 2
        return answers
        @}

    @}
    @+.about{
    def about(self, me, other):
        @between&strangers{
        common = [0] * $between_many
        if other in near[me]:
            common = $between(me, other)
        @}
        @between&!strangers| common = $between(me, other)
        @signs{
        shown = [0, 1, -1][mind[other].itself(other)["sign"]]
        @}
        faces = $faces
        x = self.think($about_sees)
        @!asks-move&!heard| return {question: self.unit($last, unit, x) for question, unit in $OTHER_UNITS.items()}
        @asks-move/heard{
        @!asks-more| answers = {}
        @asks-more| answers = {question: self.unit($last, unit, x) for question, unit in $OTHER_UNITS.items()}
        @asks-move{
        moves = [self.unit($last, 16 + k, x) for k in range($moves)]
        answers["move"] = moves.index(max(moves))
        @}
        @heard{
        message = [self.unit($last, 28 + k, x) for k in range($says)]
        @whole| answers["message"] = [sign(y) for y in message]
        @real| answers["message"] = [int(max(-1, min(1, y)) * 64) for y in message]
        @}
        return answers
        @}

    @}
    def think(self, x):
        # From layer to layer, up to the last one. What a unit gives out has a limit.
        for layer, (inputs, units, first) in enumerate($LAYERS[:-1]):
            @!positive| x = [max(-$limit, min($limit, self.unit(layer, unit, x))) for unit in range(units)]
            @positive&whole| x = [max(0, min(1, self.unit(layer, unit, x))) for unit in range(units)]
            @positive&real| x = [max(0.0, min(1.0, single(0.5 + self.unit(layer, unit, x) / 4))) for unit in range(units)]
        return x

    @whole{
    def unit(self, layer, unit, x):
        return sum(map(mul, self.weights[layer, unit], x))
    @}
    @real{
    def unit(self, layer, unit, x):
        # Real numbers are rounded to 32 bits and added up in the same order as in the engine, so that both play the
        # same world to the last digit.
        ones = array("f", map(mul, self.weights[layer, unit], x + [0.0] * (-len(x) % 4)))
        twos = array("f", map(add, ones[::2], ones[1::2]))
        total = 0.0
        for four in array("f", map(add, twos[::2], twos[1::2])):
            total = single(total + four)
        return total
    @}

    @+.changed{
    @whole{
    def changed(self, dice):
        # Some weights become other ones, and at least one does.
        weights = {}
        for row, numbers in $ROWS.items():
            draws = [mix2(dice, k) for k in numbers]
            weights[row] = [
                self.other_weight(w, mix2(draw, 1)) if draw >> 52 < $bar else w for w, draw in zip(self.weights[row], draws)
            ]
        if weights == self.weights:
            row, k = pick([(row, k) for row in $ROWS for k in range(len($ROWS[row]))], mix2(dice, 2**40))
            weights[row][k] = self.other_weight(weights[row][k], mix2(dice, 2**41))
        return $Net(weights)

    def other_weight(self, w, dice):
        return another(w + $most, $levels, dice) - $most
    @}
    @real{
    def changed(self, dice):
        # One weight in ten moves a little. These also shrink, so that weights keep their usual size for ever.
        weights = {}
        for row, numbers in $ROWS.items():
            weights[row] = list(self.weights[row])
            for k, number in enumerate(numbers):
                draw = mix2(dice, number)
                if draw >> 52 < $bar:
                    move = single(single(bell(draw) * usual(len(numbers))) * NOISE)
                    weights[row][k] = single(single(weights[row][k] + move) / SHRINK)
        return $Net(weights)
    @}

    @}
    @+.mixed{
    def mixed(self, other, dice):
        # Each unit comes from the one or the other.
        weights = {}
        for layer, unit in $ROWS:
            whose = other if mix2(dice, layer << 32 | unit) & 1 else self
            weights[layer, unit] = list(whose.weights[layer, unit])
        return $Net(weights)

    @}

@when !brain
def $face(a):
    # How somebody looks to a net: in rough steps.
    @has-contest| return [1, rough(tokens[a]) - 2, rough(len(near[a])) - 2, sign(gain[a])]
    @!has-contest| return [1, rough(tokens[a]) - 2, rough(len(near[a])) - 2, 0]

@when brain
def $face(a):
    # How somebody looks to a brain: tokens and links of its own, the poorest and the richest beside it, how many tokens
    # and links those beside it have on average$face_more.
    beside = [tokens[b] for b in near[a]] or [0]
    many = max(len(near[a]), 1)
    links = sum(len(near[b]) for b in near[a])
    return [
        1, size_of(tokens[a]), size_of(len(near[a])), size_of(min(beside)), size_of(max(beside)),
        @real| size_of(single(sum(beside) / many)), size_of(single(links / many)),
        @whole| size_of(sum(beside) / many), size_of(links / many),
        @to_ground| amount_of(ground[a]),
        @!to_ground| 0,
        @memory&has-contest| amount_of(step - born[a]), sign(gain[a]) * amount_of(abs(gain[a])),
        @memory&!has-contest| amount_of(step - born[a]), 0,
    ]

@when brain&memory
def $between(me, other):
    # What their link knows, from both ends.
    @has-contest/has-gifts/has-ends/heard| mine = near[me][other]
    @has-contest/has-gifts| its = near[other][me]
    return [
        @has-contest{
        *(int(its["did"] == k) for k in range(1, $deeds)),
        *(int(mine["did"] == k) for k in range(1, $deeds)),
        (taker[me] == other) - (taker[other] == me),
        @}
        @!has-contest| 0,
        @staked| amount_of(its["staked"]), amount_of(mine["staked"]),
        @!staked| 0, 0,
        @has-gifts| amount_of(its["gave"]), amount_of(mine["gave"]),
        @!has-gifts| amount_of(1), amount_of(1),
        @has-ends| amount_of(mine["idle"]),
        @!has-ends| 0,
        @heard&whole| *mine["heard"],
        @heard&real| *(x / 64 for x in mine["heard"]),
    ]

@when brain&!memory
def $between(me, other):
    # What the other one wrote.
    @whole| return near[me][other]["heard"]
    @real| return [x / 64 for x in near[me][other]["heard"]]

@when !brain
def $between(me, other):
    # One number for each thing that the other one, or this one, can have done last.
    mine, its = near[me][other]["did"], near[other][me]["did"]
    return [int(its == k) for k in range(1, $deeds)] + [int(mine == k) for k in range(1, $deeds)]

def rough(x):
    # How often something doubled, from 1 on. It ends at 4.
    return min(int(x + 1).bit_length() - 1, 4)

@when real
def doubled(x):
    # How often something doubled, from 1 on, with straight lines between. It ends at 16.
    part, whole = frexp(single(1 + x))
    return min(single(whole - 1 + (2 * part - 1)), 16.0)

@when brain&real
def size_of(x):
    # How large something is that is usually there.
    return single(doubled(x) - 2) * 0.5

@when brain&real
def amount_of(x):
    # How much there is of something that is often not there.
    return doubled(x) * 0.5

@when brain&whole
def size_of(x):
    # How large something is that is usually there.
    return rough(x) - 2

@when brain&whole
def amount_of(x):
    # How much there is of something that is often not there.
    return rough(x)

@when brain
def dice_inputs(me, other):
    # Numbers drawn by chance at every look.
    draws = [luck("input", me, mix2(other, k)) for k in range($dice)]
    @whole| return [2 * (draw & 1) - 1 for draw in draws]
    @real| return [(draw >> 40) / 2**23 - 1 for draw in draws]

@when real
def single(x):
    # A number is rounded to 32 bits.
    return array("f", [x])[0]

@when real
def bell(dice):
    # A number around 0, mostly between -1 and 1: four dices together.
    total = sum((dice >> (13 * k)) & 0x1FFF for k in range(4))
    return single(single(total * ROOT / 8192) - 2 * ROOT)

@when real
def usual(inputs):
    # The usual size of a weight.
    return single(2 / single(sqrt(inputs)))

@when real
ROOT = $root  # the square root of 3, in 32 bits

@when real
NOISE = $noise  # how large a change is, in 32 bits

@when real
SHRINK = $shrink  # what keeps weights at their usual size
