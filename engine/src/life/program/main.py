def play(place, phase):
    # Plays one phase of a step.$then_settle
    @+luck{
    global moment
    moment = mix2(SEED, step << 5 | place)
    @}
    phase()
    @+owed&!has-deaths/+pots&!has-deaths| settle()
    @+owed&has-deaths/+pots&has-deaths{
    if near:
        settle()
    @}

@root
def main():
    global step
    steps = int(sys.argv[1]) if len(sys.argv) > 1 else 100
    begin()
    while step < steps and len(near) > 1:
        $phases
        step += 1
        if step % max(steps // 20, 1) == 0:
            links = sum(len(near[a]) for a in near) // 2
            print("step", step, "agents", len(near), "links", links, "tokens", sum(tokens.values()))
    if "--state" in sys.argv:
        # Each agent: its name, its tokens, what lies at its place, and its neighbours.
        @to_ground{
        for a in sorted(near):
            print(a, tokens[a], ground[a], *sorted(near[a]))
        @}
        @!to_ground{
        for a in sorted(near):
            print(a, tokens[a], *sorted(near[a]))
        @}

@root
main()
