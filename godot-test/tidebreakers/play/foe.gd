class_name Foe
extends Node3D
# What all machines share: life, a weak point, armour, and how they ask for a shot.

signal fired(foe: Foe, from: Vector3, kind: String) # kind: "shell" can be shot down, "bolt" is quick.
signal fell(foe: Foe)

var title := ""
var life := 10.0
var most := 10.0
var dead := false
var gone := false # It may be removed now.
var clock := 0.0
var hurt := 0.0
var charge := 0.0 # 0 to 1 while it gets ready to shoot. This is the warning to the player.
var warned := false # Its warning was heard.
var target := Vector3.ZERO
var effects: Effects
var hard := 1.0 # How much more it takes than in the clip.


# The balls that a shot can hit: [middle, radius, "weak" or "body" or "shield"].
func balls() -> Array:
	return []


func middle() -> Vector3:
	return global_position


func weak() -> Vector3:
	return middle()


# `kind` is the ball that was hit. Gives back how much was taken.
func take(power: float, kind: String, _at: Vector3) -> float:
	if dead:
		return 0.0
	var much := power * (2.0 if kind == "weak" else 1.0)
	hurt = 1.0
	life -= much / hard
	if life <= 0.0:
		dead = true
		fell.emit(self)
	return much
