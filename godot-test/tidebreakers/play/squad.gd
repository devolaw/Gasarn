class_name Squad
extends Node3D
# The three keepers as a team. The player leads one of them, and the other two fight by themselves.
# Each of them answers another question: Maren hits weak points fast, Berit breaks armour and groups, and
# Ione's lightning jumps from one machine to the next.

signal swapped
signal struck # The team attack has hit.

const ORDER := ["berit", "keeper", "ione"] # From the left to the right, as the player sees them.
const PLACES := [Vector3(2.12, 0, 0.0), Vector3(0, 0, 0), Vector3(-2.12, 0, 0.0)]
const RELOAD := 1.5
const LIFE := 100.0

var people: Array[Keeper] = []
var lead := 1
var effects: Effects
var foes: Array[Foe] = []
var life := [LIFE, LIFE, LIFE]
var ammo := [0, 0, 0]
var wait := [0.0, 0.0, 0.0]
var load_left := [0.0, 0.0, 0.0]
var hide := [0.0, 0.0, 0.0] # Seconds that a companion stays down.
var mark := [null, null, null] # Which machine each one shoots at.
var gauge := 0.0 # The team attack is ready at 1.
var strike := -1.0 # Seconds since the team attack began, or -1.
var shots: Array[Dictionary] = [] # Harpoons in the air.
var hurt := 0.0
var combo := 0


func _ready() -> void:
	for i in 3:
		var one := Keeper.new()
		one.who = ORDER[i]
		one.position = PLACES[i]
		one.clock = i * 1.7
		add_child(one)
		people.append(one)
		ammo[i] = one.about.magazine
		one.show_near(i == lead)


func leader() -> Keeper:
	return people[lead]


func swap(to: int) -> void:
	if to == lead or life[to] <= 0.0 or strike >= 0.0:
		return
	lead = to
	for i in 3:
		people[i].show_near(i == lead)
		hide[i] = 0.0
	swapped.emit()


# The first thing on the way from `from` along `way`.
func seek(from: Vector3, way: Vector3) -> Dictionary:
	var best := {"far": 1000.0, "foe": null, "kind": "ground", "at": from + way * 30.0}
	if way.y < -0.001 and -from.y / way.y < 40.0:
		best.far = -from.y / way.y
		best.at = from + way * best.far
	for foe in foes:
		if foe.dead:
			continue
		for ball: Array in foe.balls():
			var to: Vector3 = ball[0] - from
			var along := to.dot(way)
			var apart := to.length_squared() - along * along
			var r: float = ball[1]
			if along < 0.0 or apart > r * r:
				continue
			var far := along - sqrt(r * r - apart)
			# A weak point lies in the surface of its machine, so it wins when both are near.
			if far < best.far + (0.45 if ball[2] == "weak" else 0.0):
				if best.kind == "weak" and ball[2] != "shield" and far > best.far - 0.45:
					continue
				best = {"far": far, "foe": foe, "kind": ball[2], "at": from + way * far}
	return best


func can_shoot(i: int) -> bool:
	return wait[i] <= 0.0 and load_left[i] <= 0.0 and ammo[i] > 0 and people[i].duck < 0.1 and life[i] > 0.0 and strike < 0.0


func shoot(i: int, at: Vector3) -> void:
	var one := people[i]
	one.shoot()
	wait[i] = one.about.rest * (1.0 if i == lead else 1.7)
	ammo[i] -= 1
	if ammo[i] <= 0:
		load_left[i] = RELOAD
		if i == lead:
			effects.sounds.play("reload")
	var start := one.muzzle()
	var way := (at - start).normalized()
	var color: Color = one.about.color
	var hit := seek(start, way)
	if one.about.weapon != "lance": # Lightning brings its own sound.
		effects.sounds.play(one.about.weapon, Vector3.INF if i == lead else start, 0.0 if i == lead else -3.0)
	match one.about.weapon:
		"rifle":
			effects.muzzle(start, way, Color(1.0, 0.57, 0.2), 1.0 if i == lead else 0.6)
			effects.tracer(start, hit.at, Color(3.0, 1.9, 0.8))
			_land(hit, way, one.about.power, i, Color(1.0, 0.5, 0.15))
		"mortar":
			effects.muzzle(start, way, Color(1.0, 0.62, 0.25), 2.0 if i == lead else 1.0)
			shots.append({"from": start, "to": hit.at, "age": 0.0, "long": clampf(hit.far / 42.0, 0.08, 0.5), "who": i, "power": one.about.power})
		"lance":
			effects.muzzle(start, way, Color(0.75, 0.5, 1.0), 0.7)
			effects.lightning(start, hit.at, Color(0.72, 0.50, 1.0), 0.10)
			_land(hit, way, one.about.power, i, color)
			var last: Vector3 = hit.at
			var done := [hit.foe]
			for jump in 3:
				var next := _nearest(last, done, 5.0)
				if hit.foe == null or next == null:
					break
				effects.lightning(last, next.middle(), Color(0.72, 0.50, 1.0), 0.07, false)
				_land({"foe": next, "kind": "body", "at": next.middle()}, (next.middle() - last).normalized(), one.about.power * 0.8, i, color)
				last = next.middle()
				done.append(next)


func _nearest(at: Vector3, without: Array, far: float) -> Foe:
	var best: Foe = null
	for foe in foes:
		if not foe.dead and foe not in without and foe.middle().distance_to(at) < far:
			far = foe.middle().distance_to(at)
			best = foe
	return best


func _land(hit: Dictionary, way: Vector3, power: float, by: int, color: Color) -> void:
	effects.hit(hit.at, way, hit.kind, color)
	if hit.foe == null:
		return
	var much: float = hit.foe.take(power, hit.kind, hit.at)
	effects.number(hit.at, much, hit.kind == "weak")
	if strike < 0.0:
		if gauge < 1.0 and gauge + much * 0.0055 >= 1.0:
			effects.sounds.play("ready")
		gauge = minf(gauge + much * 0.0055, 1.0)
	if by == lead:
		combo += 1


func burst(at: Vector3, wide: float, power: float, by: int) -> void:
	effects.blast(at, 0.85)
	for foe in foes:
		if foe.dead:
			continue
		var kind := ""
		for ball: Array in foe.balls():
			if (ball[0] as Vector3).distance_to(at) < wide + ball[1] and kind != "shield":
				kind = ball[2]
		if kind:
			var where := at if foe.middle().distance_to(at) < 1.2 else foe.middle()
			_land({"foe": foe, "kind": kind, "at": where}, (foe.middle() - at).normalized(), power * (1.6 if kind == "shield" else 1.0), by, Color(1.0, 0.45, 0.12))


func damage(i: int, much: float) -> void:
	if life[i] <= 0.0 or strike >= 0.0:
		return
	if people[i].duck > 0.5:
		much *= 0.08
	elif i == lead:
		hurt = 1.0
		effects.sounds.play("hurt")
	life[i] = maxf(life[i] - much * (1.0 if i == lead else 0.5), 0.0)
	people[i].flinch()
	if life[i] <= 0.0 and i == lead:
		for k in [1, 0, 2]:
			if life[k] > 0.0:
				swap(k)
				break


func lost() -> bool:
	return life.max() <= 0.0


func team_attack() -> bool:
	if gauge < 1.0 or strike >= 0.0:
		return false
	gauge = 0.0
	strike = 0.0
	effects.sounds.play("charge")
	return true


# The leader is moved by the player, or by this too when `auto` is set.
func think(delta: float, auto: bool) -> void:
	hurt = maxf(hurt - delta * 2.0, 0.0)
	for i in 3:
		var one := people[i]
		wait[i] -= delta
		hide[i] -= delta
		if load_left[i] > 0.0:
			load_left[i] -= delta * (1.6 if one.duck > 0.5 else 1.0)
			if load_left[i] <= 0.0:
				ammo[i] = one.about.magazine
		var down: bool = life[i] <= 0.0
		if down:
			one.ducking = true
		if strike >= 0.0:
			one.ducking = false
			continue
		one.ready_to_shoot = move_toward(one.ready_to_shoot, 0.62 if load_left[i] > 0.0 and not one.ducking else 1.0, delta * 4.0)
		if down or (i == lead and not auto):
			continue
		one.ducking = hide[i] > 0.0
		if mark[i] == null or not is_instance_valid(mark[i]) or mark[i].dead or (effects.rng.randf() < delta * 0.25):
			mark[i] = _choose(i)
		if mark[i] == null:
			one.aim = one.aim.lerp(Vector3(one.position.x * 0.6, 1.9, 12), 1.0 - exp(-2.5 * delta))
			continue
		var wish: Vector3 = mark[i].weak() + Vector3(sin(clock_of(i) * 2.1), cos(clock_of(i) * 1.7), 0) * (0.05 if i == lead else 0.16)
		one.aim = one.aim.lerp(wish, 1.0 - exp(-(10.0 if i == lead else 6.0) * delta))
		if can_shoot(i) and one.aim.distance_to(wish) < 0.55:
			shoot(i, one.aim)
	_move_shots(delta)
	if strike >= 0.0:
		_strike(delta)


func clock_of(i: int) -> float:
	return people[i].clock


# Each one takes what fits her weapon.
func _choose(i: int) -> Foe:
	var best: Foe = null
	var most := -INF
	for foe in foes:
		if foe.dead or foe.global_position.z > 15.0:
			continue
		var worth := -foe.global_position.distance_to(people[i].position) * 0.3 + effects.rng.randf() * 1.5
		if foe is Gull:
			worth += [0.0, 2.0, 3.5][i]
		elif foe is Shellback:
			worth += [4.0, 2.0 if foe.shield <= 0.0 or foe.open > 0.0 else -3.0, 0.0][i]
		if worth > most:
			most = worth
			best = foe
	return best


func _move_shots(delta: float) -> void:
	for i in range(shots.size() - 1, -1, -1):
		var shot := shots[i]
		var was: Vector3 = shot.from.lerp(shot.to, minf(shot.age / shot.long, 1.0))
		shot.age += delta
		var now: Vector3 = shot.from.lerp(shot.to, minf(shot.age / shot.long, 1.0))
		effects.add("spark", now, Vector3.ZERO, 0.05, 0.55, Color(3.2, 1.6, 0.5))
		for k in 3:
			effects.add("smoke", was.lerp(now, k / 3.0), effects.any() * 0.25, 0.45, 0.09, Color(0.30, 0.31, 0.38, 0.55), {"grow": 0.5})
		if shot.age >= shot.long:
			burst(shot.to, 1.5, shot.power, shot.who)
			shots.remove_at(i)


# 0 to 1.7 s: they raise their weapons. Then lightning marks all machines, harpoons fall, and the lamp burns.
func _strike(delta: float) -> void:
	var was := strike
	strike += delta
	var middle := Vector3(0, 1.4, 8.0)
	var alive := foes.filter(func(f: Foe) -> bool: return not f.dead)
	for i in 3:
		people[i].ready_to_shoot = 1.0
		var goal: Vector3 = alive[i % alive.size()].weak() if alive else middle
		people[i].aim = people[i].aim.lerp(goal, 1.0 - exp(-5.0 * delta))
	var at := func(t: float) -> bool: return was < t and strike >= t
	if strike > 0.9 and strike < 1.8:
		for one in people:
			var c: Color = one.about.color
			effects.add("spark", one.muzzle(), Vector3.ZERO, 0.04, (strike - 0.9) * 1.3, Color(c.r * 3.0, c.g * 3.0, c.b * 3.0))
			effects.add("spark", one.muzzle() + effects.any() * 0.5, Vector3.ZERO, 0.12, 0.06, Color(c.r * 3.0, c.g * 3.0, c.b * 3.0))
	for k in 5:
		if at.call(1.95 + k * 0.10):
			var foe: Foe = alive[k % alive.size()] if alive else null
			var spot := foe.middle() if foe else middle + effects.any() * 3.0
			people[2].shoot()
			effects.lightning(people[2].muzzle(), spot, Color(0.72, 0.50, 1.0), 0.16)
			effects.lightning(spot + Vector3(effects.any().x * 3.0, 14, 5), spot, Color(0.72, 0.50, 1.0), 0.26)
			effects.shake = maxf(effects.shake, 0.5)
			if foe:
				_land({"foe": foe, "kind": "body", "at": spot}, Vector3.DOWN, 9.0, 2, people[2].about.color)
	for k in 4:
		if at.call(2.45 + k * 0.13):
			var foe: Foe = alive[k % alive.size()] if alive else null
			var spot := foe.middle() if foe else middle + effects.any() * 3.0
			people[0].shoot()
			effects.sounds.play("mortar")
			effects.muzzle(people[0].muzzle(), Vector3.BACK, Color(1.0, 0.62, 0.25), 1.6)
			shots.append({"from": people[0].muzzle(), "to": spot, "age": 0.0, "long": 0.16, "who": 0, "power": 14.0})
	if strike > 2.95 and strike < 3.95:
		var start := people[1].muzzle()
		var end := (people[1].aim - start).normalized() * 30.0 + start
		people[1].kick = 0.7
		effects.add("star", start, Vector3.ZERO, 0.05, 0.45, Color(3.0, 1.7, 0.6))
		effects.light(start, Color(1.0, 0.65, 0.25), 4.0)
		for thick: Array in [[0.85 + 0.10 * sin(strike * 50.0), Color(2.2, 0.85, 0.15)]]:
			effects.add("ray", (start + end) / 2.0, (end - start).normalized() * 0.01, 0.03, thick[0], thick[1], {"long": start.distance_to(end) / thick[0]})
		effects.shake = maxf(effects.shake, 0.65)
		if int(strike * 12.0) != int(was * 12.0):
			for foe in alive:
				_land({"foe": foe, "kind": "weak" if foe == alive[1 % alive.size()] else "body", "at": foe.middle()}, Vector3.BACK, 4.5, 1, Color(1.0, 0.55, 0.15))
	if at.call(2.95):
		effects.sounds.play("ray")
	if at.call(3.95):
		effects.flash = maxf(effects.flash, 0.12)
		struck.emit()
	if strike > 4.5:
		strike = -1.0
