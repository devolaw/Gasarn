class_name MakingOf
extends RefCounted
# Lets a game show its own making in one unbroken shot. Works for any kind of game, 2D or 3D.
#
# Everything on the screen keeps its look at every step: a sketch, a box or a blank card first, and the
# finished art last. `look` is one number that says where the game is now: 1 is the first step, and 2.5
# is halfway from step 2 to step 3. The game draws everything by that number and never stops playing.
#
#   var show := MakingOf.new(3)                      # the newest step
#   func _physics_process(delta):
#       var game_delta := show.advance(delta)        # slower during a change
#       draw_things(show.passed(1, distance_from_hero))   # 0 = old look, 1 = new look
#       if show.ended(15.0): get_tree().quit()
#
# It prints what the share tool needs, in seconds of the video:
#   LOOK <second> <step>                                       a change into this step starts
#   MOMENT <second> <score from 0 to 100> <what happened>      something worth showing

# The video opens with the finished game behind the user's prompt. Then everything falls back to step 1.
const FIRST_CHANGE := 3.9
const FALL_BACK := 0.9
const CHANGE := 2.9 # Seconds that a change takes.
const REST := 1.5 # Seconds of normal play between two changes.
const SLOWEST := 0.4

var filming := "--making-of" in OS.get_cmdline_user_args()
var demo := "--demo" in OS.get_cmdline_user_args()
var steps := 1
var look := 1.0
var clock := 0.0 # Seconds of video.
var time := 0.0 # Seconds of the game, which slow down during a change.
var started := 0 # How many changes have started.
var on_change := Callable() # Called with the number of the step when a change into it starts.


func _init(newest_step: int) -> void:
	steps = newest_step
	look = float(steps)


func advance(delta: float) -> float:
	clock += delta
	var step_time := delta * speed()
	time += step_time
	if filming:
		look = float(steps)
		for i in steps:
			var at := _start(i)
			if clock < at:
				break
			var long := FALL_BACK if i == 0 else CHANGE
			look = lerpf(float(steps) if i == 0 else float(i), i + 1.0, minf((clock - at) / long, 1.0))
			if started == i:
				started += 1
				print("LOOK %.2f %d" % [clock, i + 1])
				if on_change.is_valid():
					on_change.call(i + 1)
	return step_time


# Change 0 falls back to step 1. Change 1 goes to step 2, and so on.
func _start(change: int) -> float:
	return FIRST_CHANGE + (0.0 if change == 0 else FALL_BACK + REST + (change - 1) * (CHANGE + REST))


func speed() -> float:
	if not filming:
		return 1.0
	var slow := 0.0
	for i in steps:
		var long := FALL_BACK if i == 0 else CHANGE
		var middle := _start(i) + long * 0.5
		slow = maxf(slow, 1.0 - smoothstep(long * 0.35, long * 0.7, absf(clock - middle)))
	return lerpf(1.0, SLOWEST, slow)


# How far the change after this step has gone, from 0 to 1.
func part(step: int) -> float:
	return clampf(look - step, 0.0, 1.0)


# The same for one thing. The change spreads out from the hero like a wave. `away` is 0 at the hero and
# 1 at the far end of the screen. Shaders can use the same sum.
func passed(step: int, away: float) -> float:
	return smoothstep(0.0, 1.0, part(step) * 2.0 - clampf(away, 0.0, 1.0))


func moment(score: int, text: String) -> void:
	print("MOMENT %.2f %d %s" % [clock, score, text])


func ended(game_seconds: float) -> bool:
	return (filming or demo) and time >= game_seconds
