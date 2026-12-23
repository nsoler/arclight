# ArclightVFX Help

ArclightVFX Compositor (beta) is a node-graph compositor: build a graph of nodes in the
**Node Graph** at the bottom, see the result in the **Viewer**, and edit the
selected node in **Properties** on the right. On macOS, ⌘ stands for Ctrl.

## Node graph

| Action | How |
|---|---|
| Add a node | Right-click (the node browser; type to search) |
| Connect | Drag from an output (circle) to an input (square), or the other way; or drop the wire anywhere on a node: it takes the first free input that fits, not the mask (or the node's output) |
| Select a wire | Click it (it lights up); **⌫** disconnects it |
| Wire menu | Right-click a wire: **Insert 3D Camera Setup**, **Insert Node…**, **Delete connection** (and **Remove bends** on a bent wire) |
| Bend a wire | **⌘/Ctrl-click** a wire to add a bend point; drag it to move it, **⌘/Ctrl-click** it to take it out. A bend nearly level or plumb with the bend or port either side snaps to it, so right-angle routes come out square (a guide line shows it); hold **Alt** to place it freely. Straight wires run in legs between bends, curved ones pass smoothly through them |
| Disconnect / reroute | Drag a connected input away |
| View a node | Double-click it, or **V** |
| Delete | **⌫** (Backspace) or **Delete** |
| Frame all | **F** |
| Pan | Middle-drag or **⌥**-drag (Alt) |
| Zoom | Scroll or pinch |

**Fit** (top-right corner of the Node Graph) or **F** with the pointer over it frames every node and backdrop.

## Group nodes

A **group node** stands for a set of nodes, so a big graph reads as a few
blocks. Select nodes and press **⌥G** (pointer over the Node Graph), or
use **Edit ▸ Group** or a node's right-click menu. The nodes are replaced
by one node; wires that crossed the selection's edge become its inputs
(one per outside node feeding in) and outputs (one per inside node used
outside). Rendering is exactly the same as before.

- **Open** a group: double-click it, or select it and press **Enter**.
  Only its nodes show, with an **Input** stub for each input and an
  **Output** stub for each output. Drag from an Input stub's port to an
  inner node to feed it from outside; drag an Output stub's port to an
  inner node's output to offer that node instead.
- **Go back out**: **Shift+Enter**, or click a name in the breadcrumb at
  the top-left (**Top › Look › …**).
- New nodes and pastes go into the open group. Groups can hold groups.
- Right-click a group to change its title, open it, **Ungroup** it
  (**⌥⇧G**: its nodes go back where it sits) or delete it with its nodes.
- Copy and paste, Import project and templates bring a group with
  everything inside it.

Over the Node Graph: **Shift+Tab** opens the node browser at the pointer (like right-click); **Shift+R**, **Shift+T**, **Shift+M** add a Media In, Transform or Merge there, into the wire under the pointer (or the selected wire), else after the selected node.

Read and Media In nodes show their clip's first frame above them (hidden when zoomed far out); click it to select the node, double-click to view it. **View ▸ Node thumbnails** turns them off.

Each node's **switch** (the dot at its top-right) turns it off: it's
bypassed, passing its input on unchanged (a Merge its background, a
Scanline Render its background plate, a Scene its first input), or
outputting nothing if it has none (a Read, Constant, Camera or light). A
node that's off is dimmed and struck through; **D** turns the selected
nodes off or on, and Properties has an **Enabled** checkbox. A Write or
Media Out that's off writes nothing. Handy for troubleshooting a chain.

A node's inputs are yellow squares (hollow when optional); a **mask**
input is violet and labelled **mask**.

### Importing a project

**File ▸ Import project…** brings a saved project's nodes (and its
backdrops) into this one, to the right of what's here, selected and
framed; one **⌘Z** takes it all back. A project file dropped on the Node
Graph does the same (dropped anywhere else, it's opened instead). Nodes
whose names are already taken here are renamed (grade1 becomes grade2,
the menu bar says which), and everything that names them follows: wires,
linked params and their formulas, Attribute Set and Delete Geo formulas
(`loc.translate`), a Curve's **Path of**, Media Out's **Audio**, and a
**Group** naming exactly that node (a pattern like `rock*` is left as
written). This project's format, frame rate, range and folder stay as
they are. The imported Reads keep reading the same files, wherever the
other project's folder is.

Renaming a node (its name in Properties) now reaches all of those too.

### Templates

A template is a set of nodes kept to use again: a grade you like, a
keying setup, a 3D rig. Select the nodes (or a backdrop, which brings
the nodes inside it) and choose **Insert ▸ Save selection as
template…**, then give it a name. **Insert ▸ Templates** puts one into
the project, in the middle of the Node Graph, selected, as one **⌘Z**
step. In the node browser (**⇧Tab**) templates are listed after the
nodes, found by the same search, and go in where the browser opened.
Names that clash are renamed, as when importing a project, and the
template's Reads keep reading the same files. **File ▸ New from
template** starts a new, unsaved project from one, with its format,
frame rate and range.

The examples in **Help ▸ Examples** are listed too, as built-in
templates. **Insert ▸ Manage templates…** renames and deletes your own
and shows their folder: `templates` in Arclight's data folder (on Linux
`~/.local/share/arclight/templates`), one project file each, so
templates can be copied to another machine.

### On a second monitor

The **⧉** button at the right of the Node Graph's tab (or **View ▸ Node
Graph in its own window**) opens the graph in a window of its own, to put
on another screen; the bottom panel keeps the Curve Editor. Close that
window (or click its **Dock**) to put the graph back; while it's out, its
tab stays in the tab row, greyed (**Node Graph ⧉**): click it to dock the
graph too. The next start opens it the way you left it, out or docked, at
the same size (where it goes on your screens is up to the desktop: drag it
to the other monitor). **View ▸ Dock all panels** puts every panel back in
the main window at once, if a window ever ends up out of reach.

The **Viewer**, the **Curve Editor** and **Properties** come out the same
way (**View ▸ … in its own window**, or the **⧉** on the Curve Editor's
tab and at Properties' heading). The viewer takes the player with it; with
the viewer out, the Node Graph and Curve Editor fill the main window. Any
of these windows can fill its screen: **Full screen** at its top, or
**F11** (again to come back), and it reopens full screen next time; a
viewer full screen on a second monitor with the graph on the first is the
usual setup.

Keys work in the window they're pressed in: in the graph's window, **F**
frames the graph, **⌘A** selects every node, **⌫** deletes, **⇧E** /
**⇧Tab** / right-click open the node browser there, and **D**, **V**,
undo, redo and save work as in the main window (so do **Tab**, which
switches the viewer between 2D and 3D, and the player's keys). **⇧E** in
the main window opens the browser in the graph's window and brings it to
the front. Files dropped on the graph's window become Media In nodes as in
the main window. In the viewer's window, **F** fits the picture, **⌘A**
selects the shape's points and the viewer's own keys (2D / 3D, G / R / S
in 3D) work as in the main window; in the Curve Editor's, **F** frames the
curves and **⌫** deletes the selected keys.

### 3D camera setup

To put a picture into 3D, use **Edit ▸ Add 3D Camera Setup** (or choose
**3D Camera Setup** in the node browser, just below Camera). It adds a
**Camera**, a **Scene** and a **Scanline Render**, wired up, in a **3D
Setup** backdrop, just before the **Viewer**, so the render shows straight
away: the picture the Viewer showed becomes the render's background (with
no Viewer, one is added; a Viewer with nothing connected takes the
selected node, or the end of the chain, as the background). To put it
somewhere else, right-click a wire and choose **Insert 3D Camera Setup**:
the picture on that wire becomes the background and the render goes on to
where the wire went. Then add Cards, meshes and lights to the Scene's free
inputs (or the render's last, empty input). The setup's Camera starts back
along +Z, far enough that a new Card (1 wide, at the origin) just fills
its frame. The 3D view shows everything the render draws, extra inputs
included.

For a Camera on its own, choose **Camera** in the node browser (or
**Edit ▸ Add Camera**). With a Project 3D selected it becomes that
projection's projector; with a Scanline Render selected it goes into the
render's camera input if that's empty; otherwise it's left unwired.

Which camera a **Scanline Render** draws through: the one on its camera
input, else the scene's first. With several cameras in the scene, pick
one with its **Camera** param: the menu beside it lists the Camera nodes
wired into the render (one on the camera input is looked for first).
Renaming that Camera keeps the render on it; a name that matches no
camera is an error saying which cameras there are.
Its size: with a background wired in, the background's (Properties says
so; Width and Height are then unused), else Width × Height (0: the
project's).
**Help ▸ Examples ▸ Cameras: one set, three views**
(`examples/cameras-three-views.json`): one Scene holds a small lit set
and three cameras (a wide one that moves, a close-up, an orthographic
top view); three Scanline Renders of that Scene each name their camera,
with a Viewer per view and a contact sheet of all three (Transform and
Merge) in the main Viewer.

To see the scene as a Camera sees it, click **Look through in 3D view** in
its Properties (spot and area lights have it too): the viewer switches to
3D through that lens; click again to come back out. The **0** key does the
same for the selected camera or light.

A Camera's **Projection** is Perspective (a pinhole: Focal length and Film
back set the view) or Orthographic: the camera sees straight down its −Z
axis with no perspective. Things stay the same size however far away, as
in a plan or elevation drawing, and **Ortho width** sets how many scene
units span the frame's width (animate it to zoom). Near and Far still cut
what's seen. In the 3D view an orthographic Camera is drawn as a box, and
looking through it (0) shows its flat view.

The first setup in a project switches the viewer to its **3D** view,
framed on the new scene, and says how to switch back (**Tab**). The
viewer's **3D** button shows a dot whenever the viewed node has a 3D
scene, and is dimmed when it hasn't.

### Merge

**Merge** puts **A** (the foreground) onto **B** (the background), in B's
frame, by its **Operation** (over, under, add, multiply, screen, min, max,
zmerge).

- **⇄ A / B** beside Operation swaps them, for any operation: B over A, in
  A's frame (the button lights while swapped).
- The **mask** input (violet) limits where A is combined: outside it you
  see B.
- **Mix** fades the whole result toward B.

### Masks

Merge, Keymix, Grade, Exposure, Saturation, Invert, Clamp, Blur, Keyer,
Color Difference Key,
Transform, Corner Pin and Lens Distort (the nodes with a **mask** input)
apply only where the mask lets them; elsewhere their input shows through. Connect any image to it, then
choose in Properties:

- **Mask channel**: what masks: its **alpha** (the default), **red**,
  **green**, **blue** or **luminance**, or one of the mask's passes
  (`matte.hero`, `depth`, …): the picker lists the passes of whatever is
  connected to the mask, and the field beside it takes any pass by name
  (picking a channel again clears it). Values are read clamped to 0–1.
- **Invert mask**: the opposite (everywhere but the mask). With nothing
  connected the node applies everywhere and Invert does nothing.
- **Mix**: how much of the result shows, on top of the mask.

### Roto following a Tracker

A **Rectangle**, **Ellipse**, **Polygon** or **Roto** can ride on a
**Tracker**: pick it in **Follow tracker** (the list shows the project's
Trackers). The shape then moves, turns and scales with the tracked motion,
as much as the Tracker solves (one track: moving, plus turning and scaling
if Track motion followed them; two or more: from their positions).

- Draw the shape on the **Follow reference frame** (the Tracker's own
  reference frame unless you set one; ↺ puts it back). There it isn't
  moved at all.
- On other frames, fix what the track misses by dragging points as usual:
  the keys you set are corrections on top of the track, so they don't
  fight it.
- The handles draw where the track has moved the shape, so you drag them
  where you see them. Motion blur follows the track too; feathers aren't
  scaled by it.
- Rename the Tracker and the shape keeps following it; delete it and the
  shape reports the missing Tracker.

### Edge Extend and clean screen plates

**Edge Extend** pushes the colors just inside a matte's edge out into
the area it leaves transparent, so a keyed foreground's edges don't
pick up dark or green fringes. The matte is the **matte** input's
chosen channel, or the image's own alpha with nothing plugged in.
**Distance** sets how far past the edge it reaches (in pixels);
**Fill everything** fills the whole frame. **Alpha: original
(unpremultiplied)** keeps the input's alpha with straight color: follow
it with **Premultiply**.

To make a clean screen plate (the empty screen) for a **Color
Difference Key**'s screen plate input or a **Keyer**'s clean plate:

1. Plug the green / blue screen plate into Edge Extend's input.
2. Plug a rough matte of the subject into **matte**: a Keyer set to
   Output **matte**, with Shrink / grow at +3 or so, so no edge is left.
3. Turn on **Invert matte** and **Fill everything**, Alpha **solid**.

The subject is filled with the screen colors around it, uneven lighting
included.

## Selecting nodes

- Click to select; **⇧** or **⌘** click to add or remove.
- Drag a box on empty space (**⇧** adds).
- **⌘A** selects all, **Esc** none.
- **⌥G** groups the selection into a group node, **⌥⇧G** ungroups it
  (both with the pointer over the Node Graph; also in the Edit menu).
- **⌘G** puts a backdrop around the selection, **⇧⌘G** removes it.
- **⌘C** / **⌘X** / **⌘V** copy, cut and paste nodes (with a selected
  backdrop, its nodes too) through the clipboard, between projects and
  running ArclightVFX windows too: a paste lands at the pointer when it's
  over the Node Graph, renames what clashes and still finds its files.
  **⌘D** duplicates the selection. Also in the Edit menu.

## Viewer

- A project can have several **Viewer** nodes; the viewer shows the one
  you last wired into, double-clicked (or pressed **V** on) or clicked,
  marked with an eye in the graph (the others read "Viewer (not shown)").
- Drag (or middle-drag) to pan; scroll or pinch to zoom.
- Double-click or **F** to fit.
- **Tab** (anywhere but in a text field) switches between **2D** (the
  image) and **3D** (the scene); so do the **2D / 3D** buttons (**3D ●**
  when the viewed node has a scene).
- The selected node's handles draw over the image: drag them to edit (a
  Transform's gizmo, shape boxes and vertices, tracker boxes, corner pins,
  a Light 2D's position, aim, cone and softness). A shape following a
  Tracker shows its handles where the track has moved it.
  When the viewer shows a node downstream of the selected one (through a
  Viewer node), its handles follow the Transforms, Crops, Resizes and
  match-moving Trackers in between, and a Card it's the image of in a
  Scanline Render (the handles sit where the render shows it, in
  perspective; of several cards, the largest on screen, named in a note),
  and drags still edit the node's own values; past something they can't
  follow (a Corner Pin, a Lens Distort, another mesh's texture, a card
  behind the camera or edge-on) they're dimmed and take no clicks, and a
  note names what's in the way: press **V** to view the node itself.
  A selected Roto or Polygon point also shows a blue feather handle out
  from the curve: drag it to soften the edge near that point alone (**⇧**
  for every selected point); Feather stays as an overall amount on top.
  **⌘**-click (or **⌘**-drag) in a Keyer or Color Difference Key picks
  the screen color.
- **Pen mode** draws a **Roto** point by point. A Roto added from the
  node menu starts in it; **P** (pointer over the 2D viewer) or the
  viewer's **Pen** button turns it on to start another (added as the menu
  adds one, after the selected node). Click to place each point; drag on
  to pull out its tangents (**Alt** moves only the outgoing one, breaking
  them). Click the first point (with 3 or more), or press **Enter**, to
  close the shape; **Esc** or **⌫** removes the last point, and **Esc**
  with none left leaves pen mode (undo removes the empty Roto). Points
  already placed can be dragged meanwhile. Until it's closed the Roto is
  an open path: it renders nothing, and Feather, Point feather and the
  feather falloff controls are grayed out (in Properties and the viewer).
  Ticking **Closed** in Properties closes it too.
- A Roto's **Feather falloff** (smooth, linear, ease in, ease out),
  **Feather strength** (above 1 the soft edge carries further out, below 1
  it pulls in) and **Feather cut-off** (coverage below it becomes none, a
  hard outer limit) shape its soft edge, per-point feather included; the
  defaults are the edge Rotos always had.
- **.** (period, pointer over the 2D viewer, not in a text field) sets a
  pivot: with a **Transform** selected, or two or more **Roto** /
  **Polygon** points, it turns on pivot mode (an orange crosshair; the
  viewer says "Pivot: click to place · . or Esc to exit · ⇧. resets").
  Click anywhere, or drag, to put the pivot there: only the pivot moves,
  never the picture (a Transform's Translate changes to make up for its
  Center). **⇧.** puts it back to Auto (the layer's middle; for points, the
  box's middle), again without moving anything; **.** or **Esc** leaves.
  On a Transform, animated Center and Translate are keyed at the current
  frame (the hint says so), as one undo step; with Rotate or Scale
  animated, the picture is held exactly at that frame only, and **⇧.** on
  an animated Center keys the Auto spot rather than clearing the keys.
  For points, the pivot is what the transform box rotates and scales
  about, for that selection (it isn't saved). The 3D view's **.** still
  frames the selection.
- **View ▸ Show frame size**: labels the viewed frame's bottom-left
  corner 0,0 and its top-right corner with its width,height (the image's
  format); on by default.
- View preferences (Show frame size; the 3D view's Solid / Lit, wireframe
  and shadows) are remembered between runs in
  `~/.local/state/arclight/view.json`; a project that saved its own 3D
  view keeps it.

## Player

| Key | Does |
|---|---|
| **Space** | Play / pause |
| **J** / **K** / **L** | Play backward / stop / play forward |
| **←** / **→** | Step a frame |
| **⌥←** / **⌥→** | Previous / next key |
| **Home** / **End** | First / last frame |

The **speaker** button on the transport plays the viewed clip's sound
(a Media In's or Read's video, through the nodes after it) while playing
forward, in step with the picture. It's silent while paused, stepping,
scrubbing or playing backward; a loop restarts it at the loop point; if
frames can't render in time the sound drops out and comes back in step.
On by default and remembered; without an output device the status line
says sound is off.

## Project settings

Each project can have a **folder**: **File ▸ New** asks for the new
project's name and folder (in the Projects folder from Preferences unless
you choose another; or none), and **Folder** in Project Settings changes
it (Browse…). File dialogs for media (Read, Media In, Read Geo, Import)
and outputs (Write, Media Out) start there; without one, in the folder
the project file is in.
Files inside the project's folder are saved relative to it (and the
folder relative to the project file, when the file is in it), so you can
move or copy the whole folder and open it elsewhere. A path you type
relative, in a File field or through MCP / Python, means relative to the
project's folder; File fields show paths in the folder relative to it
(hover for the full path).

Files outside the folder (or every file, when the project has no folder)
are saved with absolute paths, so the project won't find them on another
machine. After a save that leaves such files, the menu bar says so (once
for the same files; × dismisses it), and Project Settings shows it under
**Folder**. **File ▸ Collect Media into Project Folder…** lists every file
the project reads and writes, with frames and sizes, what collecting does
with each, the total to copy and the free space in the folder (it refuses
if they won't fit). **Collect** copies them into the folder's `media/`
(a sequence's frames, or a model with its material and texture files, in
a folder of their own there), with progress and Cancel, then points the
nodes at the copies, gives the project that folder if it had none
(**Choose…**; it starts in the project file's folder) and saves; one
**Undo** puts the paths back. Originals are never moved, deleted or
written over (a name taken by another file gets `_2`; the same file
already there is used as is), files already in the folder stay, and
missing files are left as they are. Outputs (Write, Media Out, Write Geo)
aren't copied; tick **Also point outputs** to send them into the folder's
`out/`. Scripts and agents do the same with MCP's **survey_media** (a dry
run) and **collect_media**, or `arclt.survey_media()` / `arclt.collect_media()`.

**File ▸ Project Settings…** (**⇧⌘P**) sets the project's frame size, frame
rate and frame range. Pick a format (HD, UHD, 2K or 4K DCI, 720p, PAL,
NTSC, square, vertical…) or type the width and height (⇄ swaps them), and
a frame rate (23.976 to 60, or your own). **Match media** takes the size,
rate and frame range from the selected Media In or Read (its size as in
the file). **Apply** or **OK** changes the project (one undo step);
**Cancel** leaves it as it was. The transport bar's In, Out, FPS and Format
fields change the same settings directly.

**Color** chooses the project's color management. **Legacy (sRGB / linear)**
is how every project before it works, and where projects start: 8- and
16-bit files are converted sRGB ↔ linear, EXR is taken as linear, and the
viewer shows sRGB. Or pick an OpenColorIO config: a built-in one (the ACES
CG config, ACEScg as working space), **$OCIO** (the config the `OCIO`
environment variable names, on whatever machine opens the project), or
**Config file…**. A config comes with its own defaults: its scene-linear
working space and its default display and view, each changeable below
it. A built-in config is saved under its exact version, so a later
ArclightVFX with a newer OpenColorIO renders the project the same. For now
these settings are stored only: Read, Write and the viewer start using
them in a coming version.

**Read** and **Media In** both read images and video (`.mp4`, `.mov`, …,
in upper or lower case): Read plays a video from frame 1, Media In over the
frame range it sets.

**Media Out** renders the frame range to an image sequence
(`shot.####.exr`, `.dpx`, `.tif`, `.png`, …) or a video: `.mp4`, `.mov`,
`.mkv`, `.webm`, `.mxf`, `.m4v` or `.avi`. **Codec** auto picks ProRes 422
HQ for `.mov`, VP9 for `.webm`, DNxHR HQX for `.mxf` and H.264 otherwise.
Choose DNxHR HQX / 444 for editorial (`.mov` or `.mxf`), ProRes 4444 or
VP9 + alpha to keep transparency (VP9 + alpha is the web's transparent
video, in `.webm`), AV1 for small high-quality files. A codec the
container can't hold, or one your ffmpeg lacks, is refused with a message
saying what to use; a failed encode leaves no broken file.
**Format** picks the file type and renames the file to match: a sequence
gets a frame number (`shot.####.exr`), a video loses it (`shot.mov`), and
an empty file gets a name in the project folder. **Codec** lists only
what the chosen video container can hold, and goes back to auto when a
new format can't hold the current one. Codec and FPS show only for
video, the DPX settings only for DPX.
**Audio** (video only): auto keeps the sound of the clip feeding Media
Out (a Media In or Read of a video with sound), none leaves it out, or
type a node's name. The sound covers exactly the frames you render, in
sync with the picture (silent before the clip starts; sped up or slowed
if Media Out's frame rate differs from the clip's). The Read and Media In
panels show a clip's sound (e.g. "audio 48 kHz stereo").

New **Read** and **Media In** nodes fit what they read to the project's
size (**Fit to project**), and follow it when it changes:

- **fit**: all of the picture, with transparent bars where its shape
  differs (the default for new nodes);
- **fill**: covering the frame, cropped where it overflows;
- **stretch**: exactly the frame, ignoring the picture's shape;
- **width** / **height**: matching that side, keeping the shape;
- **none**: its own size (as nodes in projects saved before this read).

## Keyframes

- Click a parameter's **◇** to set or remove a key at the current frame.
- Editing an animated parameter keys it automatically.
- Right-click **◇** for the interpolation and to jump between keys.

## Curve editor

- Click, **⇧**-click or box-drag to select keys; drag to move them.
- Double-click a curve to add a key; **⌫** deletes.
- Scroll to pan; **⌘**-scroll or pinch to zoom (**⌥**: value only, **⇧**:
  time only); middle-drag pans; **F** frames all.

## 3D view

Switch the viewer to **3D** (or press **Tab**) to see the viewed
node's scene: a Camera, Card, Cube, Sphere, Cylinder, Plane, Read Geo,
light, Scene, Camera Tracker or Scanline Render. The controls follow Blender's
defaults. ArclightVFX's world is Y up, so the top view looks down −Y and the
front view down −Z.

### Navigating

| Action | Mouse | Trackpad |
|---|---|---|
| Orbit | Middle-drag | Two-finger scroll |
| Pan | **⇧** + middle-drag | **⇧** + two-finger scroll |
| Zoom (toward the pointer) | Scroll, or **⌘** + middle-drag | Pinch, or **⌘** + two-finger scroll |

With **Emulate 3-button mouse** on, **⌥** + left-drag orbits, **⇧⌥** +
left-drag pans and **⌘⌥** + left-drag zooms.

With something selected, orbiting turns around the selection, so it stays
put on screen while the view swings round it (turn this off in
**Preferences ▸ 3D view ▸ Orbit around the selection**); with nothing
selected it turns around the middle of the view. Press **F** to bring the
selection into the middle first.

The **navigation gizmo** in the top-right corner does the same with the
mouse: click an axis of the ball to look along it, drag the ball to orbit,
and drag the hand (pan) or magnifier (zoom) buttons; the camera button looks
through the scene camera and the grid button switches perspective /
orthographic.

### Views

| Key | View |
|---|---|
| **1** / **⌘1** | Front / back |
| **3** / **⌘3** | Right / left |
| **7** / **⌘7** | Top / bottom |
| **5** | Perspective / orthographic |
| **0** | Through the selected camera, spot light or area light, else the scene camera (its frame outlined, outside darkened); again to come back out. Also **View ▸ Look through selected** |
| **2** / **4** / **6** / **8** | Orbit 15° down / left / right / up |
| **.** or **F** | Frame the selection |
| **Home** | Frame everything (over the 3D view it doesn't jump to the first frame) |
| **`** (backtick) | A pie of views: point at one and click, or let go of the key |
| **Z** | Meshes solid (lit from the view) or as wireframes |
| **⇧Z** | Solid (lit from the view) or Lit (by the scene's lights) |

The number row works as well as the numpad. Axis views switch to
orthographic until you orbit away. Orbiting leaves a camera view for the
free view from where the camera was. Looking through a spot or area light
shows where it shines (a spot's cone just fills the frame's height): move
or rotate it with the gizmo to aim it.

- **Solid / Lit** (⇧Z, the 3D toolbar, View ▸ Lit shading): Solid lights meshes from the view, for working fast; Lit lights them by the scene's lights and materials as Scanline Render does (from the view if there are no lights). Lit is the default when the scene has lights. **Shadows** (toolbar, View ▸ Lit shadows) adds the lights' shadows in Lit, once the view stops moving.

### Selecting in 3D

- Left-click a card, mesh, light, camera, locator or tracker point;
  **⇧**-click adds or removes. A selected mesh shows its edges.
- Left-drag on empty space box-selects (**⇧** adds).
- **A** selects everything; **⌥A** or **Esc** deselects (**Esc** first
  cancels a box).
- Click near a card's edge, a camera's frame or a light's icon to pick
  it (a card seen edge-on too); click again in the same spot for what's
  behind it. What a click would pick lights up under the pointer.
- Selecting an object selects its node in the graph, and the other way round.
- A card, light or camera selected in the node graph gets its gizmo
  wherever it is: viewing a node after a render (a Merge, a Grade…) still
  shows the render's scene, and a selected object that isn't in the
  viewed scene is drawn dashed so you can still move it. When it can't
  have a gizmo (behind the view, being looked through), the viewer says
  why.
- Right-click a Camera Tracker's selected points: **Place Card here** or
  **Place locator**.
- **Fit plane:** pick 3 or more ground (or wall) points over the plate,
  then **Fit plane** in the panel: a Fit Plane through them, fed by the
  tracker's point cloud. Wire it into the Scene; Receives shadows makes
  it a shadow catcher, Holdout cuts the CG it hides. **Use picked
  points** in its Properties refits it to a new selection.

### Moving, rotating, scaling

Selected objects move, rotate and scale only by dragging their gizmo's
handles.

| Key | Does |
|---|---|
| **G** / **R** / **S** | Switch the gizmo to Move / Rotate / Scale |
| **⌥G** / **⌥R** / **⌥S** | Reset translate / rotate / scale |

On a Curve's picked points (points have no gizmo), G / R / S follow the
mouse:

| Key | Does |
|---|---|
| **G** / **R** / **S** | Move / rotate / scale the picked points: they follow the mouse |
| **X** / **Y** / **Z** | Constrain to that axis (press twice for the object's own axis) |
| **⇧X** / **⇧Y** / **⇧Z** | Every axis but that one |
| A number, then **Enter** | That exact amount (`G X 2 Enter`, `R Z 90 Enter`, `S 0.5 Enter`; **-** negates) |
| **⌘** (held) | Snap: 1 unit, 15°, 0.1 scale |
| Click or **Enter** | Confirm |
| Right-click or **Esc** | Cancel |

The viewer's toolbar picks a gizmo for the selected object: **Move** (the
default: axis arrows, plane squares, a center circle), **Rotate** (axis
rings, an outer view ring, a trackball inside), **Scale** (axis cubes, the
center for all axes), **All** (arrows, rings and cubes together), or
**Select** for none; **Global / Local** sets the axes. G, R and S switch
it too; selecting a different object brings back Move (unless Select is
on). Drag a ring along its length to turn about its axis (it turns the
same way however the ring is seen, even edge-on). Gizmo drags key
animated parameters at the current frame and are one undo step each. A parameter linked to another node can't be moved
until it's unlinked.

A selected **Spot Light** shows four square handles on the edge of its
cone: drag one out or in to widen or narrow the **Cone angle**. A selected
**Area Light** shows a handle in the middle of each edge: drag one to
resize it (about its middle; the opposite edge moves too). These are one
undo step too, and key animated parameters at the current frame.

With several objects selected, the gizmo sits at their median point (the
middle of their origins), and moving, rotating or scaling works on all of
them at once: rotate and scale turn and size each one about its own center
and carry it round the median point, as Blender's Median Point pivot does.
Objects whose position or rotation is linked to another node are left out
(a linked position still turns in place). **Alt + G / R / S** resets each
selected object.

### 3D objects

- **Cube**, **Sphere**, **Cylinder** and **Plane** (3D category) make
  meshes with their own size and segments; connect an image to their
  **texture** input to wrap it on, times **Color**. The Cube's **UV
  layout** is per face (each face shows the whole texture) or atlas:
  each face gets its own cell of a 3 × 2 grid, upright seen from
  outside, +X, −X, +Y along the top row and −Y, +Z, −Z along the
  bottom, with a small gutter between the cells, so one texture paints
  every face differently and Bake Projection can bake the cube.
- **Read Splat** reads a Gaussian splat capture (`.ply`, `.splat` or
  Niantic's compressed `.spz`; `.ply` as Postshot,
  Polycam, Luma, Nerfstudio, gsplat and the INRIA 3DGS code export it:
  binary or ASCII, color detail up to spherical-harmonics degree 3), with
  **Up axis** (Y down, Z forward, the default, as COLMAP / INRIA
  `.ply` and `.splat` captures come and `.spz` is read; y for captures
  already Y up; z for Z-up tools), Translate / Rotate / Scale, **Opacity** and
  a **Color detail** cap (lower is faster). Samples: a small synthetic
  one in `examples/geo/splats.ply`, and a real capture,
  `examples/geo/hornedlizard.spz` (a horned lizard statue, 786 k splats,
  from Niantic's SPZ repository, MIT license); open
  `examples/hornedlizard.json` for it set up with a Splat Crop (the
  capture has a far-off background shell around it), a Camera and a
  Scanline Render. Splats render in Scanline Render with the
  rest of the scene: in front of, behind or through cards and meshes by
  depth; holdouts cut them out, and **Holdout** on a Read Splat makes it
  cut out what's behind it. They light themselves (no shadows from
  ArclightVFX's lights). In the passes: depth and P where a capture becomes
  half opaque, N from the strongest splat (its flat side), motion, an id
  and a matte per Read Splat, and emission; no uv. An animated Read Splat
  motion-blurs. In the 3D
  view they show as dots while you orbit and render in full a moment
  after you stop (a selected capture shows its box; the view uses only
  the first color bands, a little less view-dependent shine, while
  renders use all of them). Re-rendering the same view of a capture
  (another pass, or an edit elsewhere in the scene) reuses its sorted
  splats, so it's quick; click near a splat (its center) to select its Read Splat,
  and **F** frames splats too.
- **Splat Crop** keeps a capture's splats inside a box or sphere
  (Center, Size, Rotate; **Invert** keeps those outside), to cut it down
  or clear floaters; everything else in the scene passes through. Its
  box or sphere shows in the 3D view (purple; orange when selected):
  click its middle to select it, then its gizmo places, turns and sizes
  it (G / R / S pick which).
- **Splat Color** grades captures (**Exposure**, **Saturation**, **Gain**,
  exact from every viewing angle) and their **Opacity**; **View
  independent** drops the color's change with the angle (quicker, and
  steadier where reflections flicker).
- Geometry nodes' point sets show as dots, sized by their pscale
  attribute (2 to 8 pixels) and colored by Cd (gray without); curves as
  green lines; instances as a box round each node's copies. Click one to
  select the node that made it. **Geo Info:** the viewer's **Sheet**
  toggle shows the viewed scene's geometry as a table under the view
  (points, faces, instances, curves and their attributes, and a **Cloud**
  tab for Camera Trackers' points, numbered as the tracker numbers them).
  **World** shows P and N in world space (attributes stay as stored);
  under **Selected only**, cloud points picked in the 3D view narrow the
  Cloud tab. To pick single points of point sets or mesh vertices, turn on
  **Points** in the 3D toolbar: a click picks the nearest point (not
  through a surface), **⇧**-click adds or removes one, a drag boxes them
  (mesh vertices facing the camera), a click on nothing or **Esc** clears
  the picks (Esc again then deselects as usual). Picked points show
  orange; under **Selected only** a point set or mesh with picks shows
  just those rows in **Points** / **Mesh points**. Picks aren't saved;
  with Points off, clicks pick objects as before. **Help ▸ Examples ▸
  Geo Info: picking points and vertices** (`examples/Geo-Info-Picking.json`)
  walks through it on its backdrops: a sphere with a few hundred points and
  a cube to pick on, and a ~200k-point Scatter, points_heavy, saved off
  (select it, **D**) to try picking at scale. MCP / Python:
  **geometry** (`node.geometry(frame, domain)`; no Cloud, values in each object's own space). **Transform Geo** moves, turns and scales
  what's in a scene about a pivot, everything or one node's (Group: a name
  or a pattern like rock*); cameras and lights stay put unless you tick
  Cameras and lights. **Scatter** puts points over the meshes and cards
  of the scene it's given (or inside closed meshes, or at the camera
  tracker's points). Density sets how many a unit of area; a mesh
  attribute named in Density attribute, or a mask image (painted or
  keyed, read at the surface's uvs or through a camera), thins them where
  it's dark. Raising the density or painting the mask keeps the points
  already there where they are, so what's placed on them doesn't jump.
  Min distance spreads them evenly; Seed gives another arrangement.
  **Points from Geo**, **Grid Points** and **Line Points** make points to
  put copies on: a model's corners or faces, a jittered grid, a row along
  a line. **Normals** makes meshes smooth, faceted, or smooth with crisp
  edges past an angle (a cylinder's side smooth, its caps sharp).
  **Subdivide** makes meshes finer: Loop rounds them off, linear keeps
  their shape for Displace to work on. **Displace** pushes meshes' points
  out along their normals (in where Amount is negative) by smooth 3-D
  noise (Frequency, Offset to drift, Octaves, Seed), a float attribute
  (from Attribute Noise or Attribute from Image), or an image's
  brightness less Midlevel, read at the uvs or through a camera (a
  shadow catcher shaped by a depth plate). Seams stay closed; Subdivide
  first for detail. **Extrude** pushes meshes' faces out along their
  normals by Distance, with walls joining them to where they were:
  Individual lifts each face on its own (Inset shrinks its top, for
  panels and windows), Region moves connected faces together (a
  building's roof raised as one). Which faces, and how far each: a
  float face attribute named in Weight (`extrude` by default; Attribute
  Set on faces, e.g. `random(@id) < 0.3` for a third of them); faces at
  0 stay put, and all go when there's no such attribute. The walls get
  the face attribute `side` = 1, to color or delete them.
  **Delete Geo** removes points, faces or instances inside or outside a
  box or sphere you place in the 3D view (its gizmo moves and sizes it), or
  where an expression is true: `@P.y < 0` drops everything below the
  ground, `random(@id) < 0.3` thins a scatter by a third, the same third
  every time. **Attribute Set** works out attributes for every point (or
  mesh point, face, instance) from a formula: Cd to color them, pscale to
  size what Instance on Points puts there, P to move them (`@P + [0,
  noise3(@P * 2) * 0.3, 0]` lifts a scatter into dunes). Formulas read the
  element with @ names and other nodes' params by name, so a locator can
  push points away from it (`dist(@P, locator1.translate)`). Up to four
  rows, in order. **Attribute Noise** puts smooth 3-D noise into an
  attribute: sizes (pscale), colors (Cd, vec4), or any name for formulas;
  Offset animated makes it drift; a Falloff region limits it.
  **Falloff** weighs points by their distance to a Locator, a curve or a
  region (1 near, 0 far): use @weight in Attribute Set to scale, color or
  delete them by distance. **Attribute from Image** reads an image at
  each point: through a camera (color scattered rocks by the plate they
  sit on) or at its uv (a painted map); then use @Cd or the luminance in
  formulas. **Attribute Transfer** carries attributes from another
  geometry's nearest points: set colors on a few points and spread them
  to many, or give scattered points the nearest tracker point's values.
  **Instance on Points** puts a copy of a prototype (the
  meshes, cards or splats wired to its second input) at every scattered
  point: rocks on a ground, a crowd of cards, trees. Each point picks one
  at random (the same every frame), by its variant attribute, or in turn,
  and is turned by its N (or orient), sized by pscale and tinted by Cd: a
  mesh or lit card takes the color; an unlit card's picture isn't tinted,
  only faded by Cd's alpha. Face camera turns cards toward the camera
  wired to its third input. The copies render with shadows and motion
  blur, and each gets its own number in the id pass. **Realize
  Instances** makes them ordinary objects when a later node needs to edit
  them. **Curve** makes a 3D curve: through points you place (straight,
  smooth, or Bezier with handles), or along another node's path over a
  range of frames, such as the camera a Camera Tracker solved. Each point
  knows its direction (tangent, and N), how far along it is (u) and an up
  direction that doesn't twist, so copies set along it with Instance on
  Points stand upright and face along the curve. **Resample** spaces a
  curve's points evenly, by count or by length. **Curve to Mesh** turns
  curves into geometry: a tube (a circle profile: cables, pipes), a flat
  ribbon (roads, strips), or any closed curve you wire in as the profile,
  swept along each curve and kept upright by the curve's frame. A pscale
  attribute along the curve tapers it; open tubes get caps; textures run
  along and around it. **Points on Curve** sets points along curves (a
  count, a spacing, or the curve's own points), each knowing the curve's
  direction and up, so Instance on Points stands fence posts or lampposts
  along a road, facing along it. A profile curve is read flat in its own
  X and Y, wherever it sits in the scene; ribbons and open profiles have
  no end caps (caps close a tube's ends only). With a Curve selected,
  its points show as squares in the 3D view. Click one to pick it
  (Shift-click for more), drag it, or press G, R or S to move, turn or
  scale the picked points about their middle (with nothing picked, the
  curve's gizmo moves the whole curve; G / R / S pick which). A Bezier
  curve's picked points show their handles: drag one to shape the curve,
  holding Alt to move it alone.
  Ctrl-click (Cmd on a Mac) adds a point after the picked one, on
  whatever is under the pointer; Ctrl-click on the curve itself inserts a
  point there. Delete removes the picked points. **Particles to Points**
  turns a particle stream back into points at the current frame, with
  each particle's id, velocity (v), age, size (pscale), color (Cd) and
  turn (orient), plus the attributes of the point it came from: wire it
  into Instance on Points to put a mesh on every particle.
- **Example:** **Help ▸ Examples ▸ Geometry nodes** (or File ▸ Open
  `examples/geo-scatter.json`) opens it as a new project: a masked Scatter
  of rocks and bush cards, sized and colored by Attribute Set and copied
  by Instance on Points, under a sun with shadows.
- **Read Geo** reads an OBJ file (with its MTL colors and textures), a
  glTF file (.gltf, .glb) or an Alembic cache (.abc): its meshes move and
  deform frame by frame. **Frame rate** (set to the project's when you
  add the node) and **Frame offset** say which time of the cache each
  frame shows: (frame + offset) / rate seconds. Alembic has no
  materials, so its meshes come in white; turn on **Override material**
  to shade them. Only Ogawa .abc files are read (Alembic 1.5 and later
  write them; an old HDF5 one says to re-export).
  **Also read** takes more from an Alembic cache (a Read Geo you add
  reads all of it; older projects keep reading meshes only):
  **curves** (cubic Bezier, B-spline and Catmull-Rom curves and NURBS
  come in as smooth lines), **points** (with their ids, velocities,
  widths and other per-point values), **cameras** (moving and zooming as
  in the file; a Scanline Render's **Camera** picker lists each as
  *node/name*, and the node's name alone still means its first camera)
  and **face sets** (each a `faceset.<name>` value on the mesh's faces;
  with **Split by face set**, a mesh of its own named *mesh/set*, its
  material named after the set, and the faces in none keep the mesh's
  name). Camera film offsets, squeeze and overscan aren't used.
- **Write Geo** hands a scene's geometry to other 3D tools: an OBJ (with
  its MTL) or a glTF file (.gltf with a .bin beside it, or one .glb), by
  the file's extension, written when the graph is rendered (as Write does
  images; viewing it writes nothing); `####` in the name writes one file
  a frame. A relative path is the project folder's. **Include** picks
  meshes, cards (a textured quad each), instances, points and curves;
  **Group** narrows them to its nodes. Materials and textures go with
  them. OBJ bakes everything where it is; glTF keeps each object's
  placement, and copies of one prototype share its mesh (**Instances**
  instance) or get their own (realize). Cd goes as vertex colors; with
  **Attributes** on, glTF carries the other point attributes too (as
  `_name`), and Read Geo reads them back.
- Each has Translate / Rotate / Scale, like a Card; wire them into a Scene
  and a Scanline Render draws them with the cards.
- **Shading** sets how they take light: **unlit** (their color as it is),
  **lambert** (dull; the default) or **blinn** (with a highlight:
  **Specular** is how strong, **Roughness** how broad). **Emission** is
  light of their own. Read Geo uses the file's materials unless **Override
  material** is on.
- **Opacity** on a Read Geo fades all its meshes (each material's own
  opacity times it, shadows too), with or without Override material.
- **Opacity** on a Card fades the whole card (e.g. clouds at lower opacity
  at different depths); see-through cards and meshes (a mesh's opacity is
  its **Color**'s alpha) blend with what's behind them, nearest first,
  whatever order they're wired in. The 3D view shows it too.
- **Shading** on a Card is **unlit** by default (its image as it is);
  **lambert** or **blinn** lights it by the scene's lights, from either
  side like a real card, with Specular, Roughness and Emission as on the
  mesh nodes, and it takes shadows unless **Receives shadows** is off.

### Lights

- **Ambient Light** (everywhere, evenly), **Directional Light** (parallel,
  like the sun, down its −Z as Rotate turns it), **Point Light** (from a
  point), **Spot Light** (a cone) and **Area Light** (a glowing rectangle
  or disk) each have **Color**, **Intensity** and **Exposure** (in stops:
  +1 doubles it), and **Enabled** (off, the light stays in the 3D view but
  lights nothing).
- Point, spot and area lights fade with distance by **Decay** (0 not at
  all, 1 linearly, 2 as real light does).
- **Spot Light:** **Cone angle** across, its edge soft over **Penumbra**
  degrees; **Falloff exponent** dims it from the middle toward the edge
  (0: even across).
- **Radius** (point and spot) gives the light a soft size: highlights get
  broader and softer.
- **Area Light:** **Shape** (rectangle or disk) **Size** across, shining
  down its −Z (both ways if **Two-sided**). Its Intensity is shared over a
  **Quality** × **Quality** grid of points on it: more is smoother, and
  slower.
- **Look at:** wire a Locator, Card, Camera (any scene) into a light's
  **look at** input and the light aims at it (its first camera, card,
  mesh, locator or light), whatever its Rotate; move the target and the
  light follows. The target isn't added to the light's scene.
- **Shadows:** turn on a light's **Cast shadows** and objects between it
  and others shadow them. **Shadow softness** blurs the shadow's edge (0:
  sharp); a point or spot light's **Radius** softens it more the further
  the shadow falls from what casts it, and an area light's shadows are
  soft by themselves (each of its Quality × Quality points casts its own).
  Each object has **Casts shadows** and **Receives shadows** (a Card only
  casts). A shadow is as strong as what casts it is opaque: a 30% opacity
  card casts a 30% shadow, where its image is solid, and none where it is
  clear; turn one off to keep, say, a
  background plate from shadowing the scene. Shadows are off until you
  turn them on, so older projects render as before.
- Scripts and AI agents (MCP, Python) make lights with **create_node**
  (`light_spot`, `light_area`, …) and list them, with where they are and
  which way they point, with **scene_objects**.
- Wire lights into a Scene like objects. Without any lights, everything
  renders unlit (as cards always do); with lights, Lambert and Blinn objects
  are lit and unlit ones and cards keep their color.

## Render passes

Scanline Render can add render passes to its image: depth, position
(**P**), normal (**N**), texture coordinates (**uv**), **motion**, object
**id** and a matte per object (**matte.<node>**), and the light in parts:
**diffuse**, **specular**, **emission** (with unlit surfaces' color) and
**ambient**, which add up to the picture, **lights** (a
**light.<node>** for each light's share) and **shadow** (the light that
shadows took away: add it to the picture to take the shadows out, or
grade it to make them lighter or darker). The viewer's plane buttons show
any pass (one button a layer; **P**, **N**, **uv** and **motion** as
color).

- Choose them with **Passes** in Scanline Render's properties: **depth**,
  **P**, **N**, **uv**, **motion**, **id**, **mattes** (a **matte.<node>**
  for each object, adding up to the picture's alpha) and the lighting
  passes. Depth, P, N, uv, motion and id come from the nearest surface in
  each pixel that is at least half opaque there (where only fainter ones
  are, the nearest of those), so they aren't blurred across edges and a
  faint card in front doesn't take them from what shows through it.
- **motion** (`motion.u`, `motion.v`) is how far, in pixels (right and
  down), what each pixel shows moves by the next frame, with the camera's
  move and the objects' own animation (particles by their velocity): for
  motion blur in 2D.
- **Motion blur** (Scanline Render, 0 or 1: off, the default) renders
  that many times across the **Shutter** (in frames: 0.5 is a 180°
  shutter), **centered** on the frame, or starting or ending at it
  (**Shutter offset**), and averages them. Each pixel's times are shifted a little within the shutter, in a fixed dither pattern, so a very fast move at a low count shows fine grain rather than separate copies (and the same frame always renders the same). **Jitter shutter** (on) does that spreading; turn it off for every pixel at the same times (the look before 0.9.55: sharp copies rather than grain). Cameras, cards, meshes (their
  vertices too, if they deform) and lights move between where they are at
  the frames round each time; particles move along their velocities,
  curving with their acceleration (gravity, wind, …), so fast ones
  streak. The picture, mattes and light passes blur; depth, P,
  N, uv, motion and id stay the frame's own. 8 is usually smooth (16 for
  fast moves); each one costs about a render. Viewing the render in the
  3D view shows the blur too once the view settles (up to 8 samples;
  sharp while you move it). Particle dots streak over the same shutter.
  Looking through a moving camera or light, its own motion blurs the
  view too.
- **Textures seen small** (a card far away, or a mesh's texture at a
  grazing angle) are filtered with mipmaps, so they average out instead
  of shimmering. This works together with Anti-aliasing (each sample
  filters what it covers) and needs no setting.
- **Holdout** on a Cube, Sphere, Cylinder, Plane or Read Geo makes it draw
  nothing but cut out what is behind it (alpha 0 there); its matte still
  shows where it is.
- **Shuffle** works on passes with any node: set **In** to a pass to see it
  as color (then grade, blur or key it), take single channels with **Red /
  Green / Blue / Alpha from** (any channel, a plane such as `N.y`, or `0` /
  `1`), set **Out** to write the color back into a pass instead, and list
  passes in **Remove** (`*` for all) to drop them once used. The ▾ beside
  each field offers the usual names.
- **Shuffle** also combines channels from several images: connect more
  inputs (a spare port always waits below the last, labeled **2**, **3**,
  …, up to 32 in all). Properties lists each input's channels (R G B A and
  every pass it carries), and **Routes** is a routing table: each row sends
  one input's channel (`2:A`, `3:depth`, `1:N.x`, or `0` / `1`) to an
  output channel or pass (**R**, **G**, **B**, **A**, `depth`,
  `specular.R`, a new name), with **+ Add route** and ✕ to remove. Routes
  read the inputs as they come in, run after the fields above and before
  **Remove**; the output keeps input 1's frame. With a GPU, routes from
  any input run there too (a pass per route, so any number of inputs).
- **Matte Combine** merges several mattes into one: input 1 is the base,
  and each further input (a spare port waits below the last) is combined
  into the result so far, in port order. Properties has a row per input:
  its channel (alpha, red, green, blue, luminance, or any pass such as
  `matte.hero`, typed or picked), **Invert**, and from input 2 its
  operation: **union**, **subtract**, **intersect** or **difference**.
  Invert and operation can be keyed (the diamonds beside **Inverts** and
  **Operations**): they switch at each key, never blend in between.
  The operations are max / min ones, exact for hard mattes; **Soft**
  switches to multiplicative ones, smoother where soft edges overlap.
  **Output** gives a white matte, or input 1 with the result as its alpha;
  **Also into pass** writes the result into a pass as well.
  With a GPU it runs there, a pass per input.
- **Merge** also has **subtract** (B − A, B's alpha kept; **Swap A / B**
  for A − B), **difference** (|A − B|), **stencil** (B only where A is
  transparent) and **mask** (B only inside A); stencil and mask keep B's
  passes, A only lending its alpha.
- **Merge** with **zmerge** combines two renders by their depth: the nearer
  is in front at each pixel, its soft edges blended over what's behind.
- Writing **EXR** keeps every pass as a layer (`P.x`, `N.x`, `depth.Z`,
  `matte.<node>.A`, …) that other compositing and 3D apps read; other
  formats write the picture only.

## Particles

Particles: Particle Emitter → forces (Gravity, Wind, Turbulence, Attractor,
Vortex, Bounce, Kill, Speed Limit) → Particle Render (points, sprites,
objects) → a Scanline Render input, or Particles 2D for no camera.
Particles are simulated only where they're drawn and cached per frame;
editing a param re-simulates from the first frame it changes.

In the **3D view**, Particle Emitters show their shape and direction,
Attractors a star (and their reach), Vortices a ring round their axis,
and Bounce planes a square and normal: click to select, then drag the
gizmos to place them (Attractor, Vortex and Bounce only
move). In **2D**, while viewing a Particles 2D, select its Emitter to
drag its position, size and angle in the viewer.

**Example:** **Help ▸ Examples ▸ Particles** (or File ▸ Open
`examples/particledirectionalforce.json`) opens two streams rising off
the same card, teal and orange, each pushed its own way by its own
Gravity used as a sideways force, with Wind (no wind, only drag) slowing
them as they go. Press play.

**Help ▸ Examples ▸ Particles: a swirling plasma beam**
(`examples/plasma-beam.json`) fires a light-blue beam: three strands
spiral round a white-hot core and throw off sparks. Each strand's Emitter
circles the beam (its Translate is keyed round a ring), so the particles
it fires straight ahead trace a turning spiral; a Vortex swirls the
sparks, and blurred copies of the render added back make the glow
(additive sprites, motion blur). Press play.

- **Project 3D** projects an image from a camera onto your geometry, like
  a slide projector: connect the plate (or a painted patch) and a camera,
  and every mesh, card or instance it lands on shows it at full
  sharpness, even a simple card standing in for a building. Rendered
  through the same camera the plate comes back exactly; move the shot
  camera and the parallax is real. Occlusion keeps it off what's hidden
  from the projector, Crop and Edge keep it inside its frame with a soft
  edge, and Frame hold pins the projector (and image) to one frame, so a
  cleanup patch painted on frame 1040 stays put while the camera moves.
  Stack several: a patch over the plate. Over and Multiply lay it over or
  tint the surface instead of replacing its color; lights shade it as
  usual. **Several cameras on one set:** where two projectors overlap,
  the later one wins with a hard seam; tick **Blend with others** on
  each and they mix there instead, each weighed by its Mix, its Edge
  feather and how squarely the surface faces it. **Fade start** / **Fade
  end** (degrees from facing the projector head on) fade a projection
  out where it lands at a grazing angle and smears, so the camera that
  sees a wall straight on takes over there. **Frames** (as `1001, 1040,
  1080`) projects one tracked camera's plate from each frame listed,
  blended: a set covered from three moments of a camera move, with one
  node (it overrides Frame hold). **Help ▸ Examples ▸ Projection: a
  plate on a card from the shot camera** (`examples/projection-basic.json`)
  is the classic setup: the shot camera, held at frame 1, projects a plate
  onto a wall and a block; frame 1 renders the plate exactly, and as the
  camera moves the block's parallax (and its unseen sides) show. **Projection:
  two cameras blended on one set** (`examples/multi-projection.json`): two
  checkerboards projected from left and right onto a block and a wall,
  blended.
- **Bake Projection** freezes what Project 3D puts on cards and meshes
  into their textures and takes the projections off them, so the scene
  renders the same without the projectors, and **Write Geo** can hand
  the projected set to other tools with its textures (a .glb). **Group**
  picks the surfaces (a node name or a pattern; empty: every one a
  projection lands on). Each is baked in its uv space at **Width** ×
  **Height** (2048 square by default), unlit (lights shade it after, as
  before), with everything the render does: Mix, Crop / Edge, the
  facing fade, occlusion, blending, at the frame shown (Frame hold and
  Frames on the Project 3D still apply). **Padding** grows the bake a few
  texels into the empty uv space round it, so seams don't show a dark
  line. Surfaces baked by one node share one texture, so where their uvs
  overlap the later wins: bake them one node each (Group) unless their
  uvs are laid out apart. A mesh needs uvs; a primitive **Cube**'s six
  faces each use the whole uv square unless its **UV layout** is atlas,
  so set the Cube's UV layout to atlas to bake it. Instances aren't
  baked (Realize Instances first). **Bake Projection Texture** gives the texture itself, for a
  Write (an EXR or PNG) or another node: the projections' part only,
  alpha where they landed, so laid **Over** the surface's own texture it
  gives the bake. **Help ▸ Examples ▸ Projection: baked to a texture**
  (`examples/projection-bake.json`): the two-camera set's ground, wall and
  block (its Cube's UV layout atlas) baked, one Bake Projection each,
  rendered beside the live projection, the wall's texture in a
  second Viewer, and a Write Geo that writes `bake/set.glb` when the
  project is rendered.
- **Scanline Render** takes any number of scenes or particle streams:
  connect to its last (empty) input and a new one appears. With a Scanline
  Render selected, a Particle Emitter added from the node browser goes
  straight into its spare input. A **Scene** node gathers streams too.
- **Particle Emitter:** where they're born: a **Shape** (point, line,
  rectangle, disk, sphere, box, placed by Translate / Rotate / Scale; **On
  the surface** for a sphere's or box's skin), the surface or vertices of
  the **geometry** input (a card, a primitive, a file), or where the
  **mask** input's alpha is (for Particles 2D), or the **point set** shape
  (Points to Particles: wire a Scatter or any point set to the geometry
  input; each point sends off one particle with Each point once, or the
  points are picked at random at the Rate; a point's v sets its
  particle's velocity, pscale its size, Cd its color, life its life and
  orient its turn); an animated geometry or
  mask emits from where it is at each frame (a moving object leaves a
  trail), stepping on frame by frame, and an edit to it re-simulates
  only from the first frame it changes. **Rate** a frame from
  **Start** to **End frame**, plus a **Burst** at the start. They leave
  along **Direction** at **Speed** (units a second) within a **Spread**
  cone, with variations; **Life** (frames), **Size** and **Color** change
  to their end-of-life values; **Rotation** and **Spin** turn sprites and
  objects. The same **Seed** always gives the same particles;
  **Substeps** split frames for fast motion; **Pre-roll** starts early.
- **Forces and constraints**, each a node in the chain with **Strength**
  (0: off) and **Start / End frame**: **Gravity** (an acceleration),
  **Wind** (drag toward a wind velocity), **Turbulence** (swirling curl
  noise), **Attractor** (pulls to a point; negative pushes), **Vortex**
  (swirls round an axis), **Bounce** (a floor plane, with bounce and
  friction), **Kill** (by age, or inside / outside a sphere or box) and
  **Speed Limit**.
- **Particle Render:** how they look. **Points**; **sprites** (camera-facing
  squares or disks, tinted by their color, textured by the **texture**
  input, faded from **Opacity** to its end value, **over** or
  **additive** for sparks and fire); **Texture frames** takes the texture
  at the frame rendered, or as a **sequence** (its frames Sequence first
  to Sequence last, each rendered once and kept until it changes), each
  sprite showing the image **Texture images** picks: **by age** (the
  sequence once over its life), **cycle** (round and round at Rate images
  a frame, each particle starting on its own), **play** (from the first
  at Rate images a frame as it ages, holding the last) or **loop** (the
  same, round and round); with **Random start**, play and loop start
  each particle on an image of its own; or **objects** (a copy of the **objects** input's meshes at each
  particle, one at random when there are several, scaled by size and
  facing along their velocity, spinning, or as modelled). Rendered by
  Scanline Render with everything else, behind nearer surfaces; its
  **Motion blur** streaks them along their paths (curving under gravity
  and other forces), and its **motion** pass gives their motion vectors.
- **Particles 2D:** no camera: x and y are frame pixels (y down) and size
  is pixels, drawn over the **background** as Particle Render says. Pair it
  with an emitter's **mask** shape to emit where an image is.
- In the **3D view**, particles show as colored dots.
- Scripts and AI agents: create the nodes with **create_node**
  (`particle_emitter`, `particle_gravity`, …, `particle_render`,
  `particles_2d`) and read particles with **particles** (Python:
  `node.particles(frame)`): ids, positions, velocities, ages, sizes,
  colors.

## Light 2D

**Light 2D** lights a flat image: a lamp on a plate, a spot on a wall, the
sun coming from one side.

- **Type:** **spot** (from **Position** toward **Direction**, within **Cone
  angle**, its edge soft over **Softness** degrees, fading to half at
  **Reach** pixels; 0 doesn't fade), **area** (a rectangle or ellipse
  **Size** across, turned by **Rotation**, its edge soft over **Feather**
  pixels), **point** (full at Position, nothing past **Radius**, falling
  faster with a higher **Falloff**) or **directional** (across the frame
  toward Direction, fading over **Gradient** pixels past Position; 0 lights
  everything). Directions are degrees: 0 points right, 90 down. The panel
  shows only the type's own settings.
- **Color**, **Intensity** and **Exposure** (stops) set how strong;
  **Blend** puts it on by **add**, **screen** (adding, but easing off near
  white) or **multiply** (the image lit by it alone: dark where it doesn't
  reach).
- **Normals** input: a render's **N** pass (or a normal map, RGB 0–1 for
  −1–1) makes it real relighting: the image is shaded as a surface, the
  light **Height** pixels above it (a directional light at **Elevation**
  degrees), with a **Specular** highlight (**Roughness** sharp to broad).
  A **depth** input (a Z pass × **Depth scale** pixels) moves the surface
  back from the light. Without normals it's a shaped glow.
- **mask**, **Mix**, **Mask channel** and **Invert mask** limit it, as on
  other nodes. Stack several Light 2D nodes for several lights.
- **In the viewer** (node selected): drag the middle to move it, the round
  knob to aim it (**⇧** snaps to 15°), a square on a cone edge to open or
  close the cone, a dot inside it to set the softness, a point light's
  square to set its radius and a directional light's to set its gradient;
  an area light has a box's handles (corners and edges size it, the stem
  turns it). Animated settings get a key at the current frame.

## Camera Tracker

- **Track & Solve** in its panel follows features through the frame range
  and solves the camera; **Export** adds a Camera, the point cloud, a
  Scene and a Scanline Render over the plate.
- **How good is the solve?** The top of its Properties shows the overall
  error (RMS, in pixels) in large type: **green** under 0.5 px (good),
  **amber** under 1 px (usable), **red** from 1 px (high: delete bad points
  or mask things moving through the shot), with the worst frame and the
  point count. Under it, a strip chart has a bar per frame (the dashed
  line is 1 px): hover for a frame's error, click a bar to go to that
  frame. The solved points in the viewer, and in the 3D view, take the
  same colours by their own error (solves saved before per-point errors
  were kept draw them blue); hover a point for its error.
- **Set the floor:** select 3 or more points on the floor in the viewer,
  then **Ground plane** in the floating panel (it levels the solve so
  they're at height 0); then **Set origin** (one point) and **Set scale**
  (two points and their distance apart). **Fit plane** adds a floor
  surface on them, e.g. a shadow catcher.
- **Delete bad points:** select points in the viewer and click **Delete
  points** in the floating panel, or press **⌫**. Their feature tracks are
  left out and the camera is solved again from the rest, without tracking
  the shot again. The panel then reports the change, e.g. "Deleted 4
  points: error 0.84 → 0.61 px". The new solve is fitted onto the old one,
  so your ground, origin and scale stay and a linked Camera doesn't jump.
  A Point Cloud made by Export or Fit plane follows the new solve too, and
  each Fit Plane on it keeps its points. A Fit Plane left with fewer than
  3 of its points goes onto a copy of its old cloud, and the message names
  it. ⌘Z undoes the whole deletion in one step.
- **Select worst** in the floating panel selects every point over the
  error you set (the node's Max error to start with), or the worst 5% if
  none is over it. Look them over, then delete them.
- **Re-solve** in the panel solves again from the kept tracks with the
  current settings (Max error, Solve, focal and so on). Deleted points
  stay out. **Track & Solve** tracks the shot afresh and brings every
  point back, and so does **Clear solve**. Solves saved before tracks were
  kept need a new Track & Solve before points can be deleted.
- ⌫ and Delete with the pointer over the viewer only ever delete things
  in the viewer (points, keys), never nodes. Delete nodes from the Node
  Graph.
- With **Linked** on (the default) the exported Camera follows the solve
  live: its Translate, Rotate, Focal and Film back read the Camera
  Tracker's solve at every frame, so re-solving or setting the origin,
  ground or scale updates it. In Properties each linked param shows
  "← camera_tracker1 · solved rotate"; **Bake** keys it on every solved
  frame instead, **Unlink** keeps the current frame's value. With Linked
  off, Export keys a copy as before.
- With it selected, select solved points in the viewer (click, **⇧**-click,
  drag a box) to place a Card or Locator on them, or to set the origin,
  ground plane and scale.
- The same picking works over a Scanline Render of the solved scene, so
  you can place things while looking at the render: select the render (or
  its camera, or the node you're viewing downstream of it) and the solved
  points show over it. This works for an Export with Linked on, and for a
  baked Export as long as the tracker is still the render's background.
- **Solve**: **Free move** for a camera that travels, **Tripod** for one that
  only turns about its center (a pan or tilt), or **Auto** (the default),
  which solves as Tripod when no frames show parallax and the camera only
  turns, and says so. Free move refuses a shot that only turns and
  suggests Tripod.
- A tripod solve keeps the camera in one place (the exported Camera is
  keyed on rotation only) and puts the points on a sphere **Tripod
  distance** away, as they have no depth. Cards still go on them; setting
  the scale only changes the sphere's size.
- Connect a **mask** (an animated Roto, say) over anything moving through
  the shot (people, cars): no features are found under it and features
  that move into it are dropped, so only the set drives the solve.
  **Mask channel** and **Invert mask** read it as on other nodes.
- **Solve lens distortion** also solves the lens's barrel or pincushion
  bend (Lens Distort's **K1** and **K2**, about the frame's center), shown
  in the panel. **Export** then adds a **Lens Distort** that undistorts the
  plate, with the render over it; to put CG back on the original plate
  instead, bend the render with a Lens Distort set to **Distort** with the
  same values. It needs a shot with depth and camera movement (over a flat
  wall a bend of the lens and of the scene look alike), and isn't solved
  for Tripod shots.

## Preferences

**Edit ▸ Preferences** (**Ctrl/⌘+,**) holds your settings, kept in
`~/.config/arclight/settings.json` (still fine to edit by hand; keys it
doesn't know are kept). **Apply**, **OK**, **Cancel**, **Reset to
defaults**.

- **General:** plugin folders, the played-frame cache (MB) and the MCP
  `--http` address (these take effect at the next start).
- **Interface:** scale, theme (follow the system, dark or light),
  snapping nodes to the graph's grid, curved or straight wires.
- **Files and safety:** **Autosave** every N minutes (0: off) writes
  unsaved changes to `<project file>.autosave` beside the project (an
  unsaved project's to `~/.local/state/arclight/autosave/`), never over
  the project, and removes it when you save; **File ▸ Open Recent** shows
  the last N projects; **Undo levels**; the **Projects folder** (where
  File ▸ New makes projects' folders and where Open starts).
- **New project:** the format, frame rate and frames File ▸ New starts
  with (or use **Save as defaults** in Project Settings).
- **3D view:** **Emulate 3-button mouse** (Alt + left-drag navigates);
  **Orbit around the selection** (on by default);
  two-finger scroll orbits (⇧ pans) or pans (⇧ orbits); zoom toward the
  pointer or the middle of the view; **Invert zoom** (wheel, ⌃ + scroll,
  ⌃ + middle-drag); **Shading** for projects without their own 3D view:
  Automatic (as last chosen, else Lit with lights), Solid or Lit.
- **Performance:** **GPU acceleration** (on by default) renders on the
  graphics card where ArclightVFX can; anything not done on the GPU, and
  any GPU error, renders on the CPU instead, so pictures never fail
  because of it. It takes effect when applied, without a restart. Under
  it, what's in use now: the graphics card and its API (Vulkan on Linux,
  Metal on macOS), or "Using the CPU" and why (turned off, no GPU found,
  an error). Setting `ARCLIGHT_GPU=0` in the environment turns it off
  whatever Preferences say (the checkbox is then greyed). GPU and CPU
  results match within a very small tolerance, not bit for bit;
  `arclight render --cpu` renders on the CPU only. On the GPU so far:
  Scanline Render and the 3D view's shaded meshes and cards (every light
  and pass, anti-aliasing, see-through stacks, shadows, motion blur),
  Gaussian splats (the 3D view orbits a capture several times faster), and
  particle sprites where they cover much of the frame (big or many:
  smoke, dust; small ones are quicker on the CPU). A frame where a shadow
  is cast by something see-through (a card less than opaque, a texture
  with transparency) still renders on the CPU.

## GPU self-test

**Help ▸ GPU self-test** runs each GPU operation and the CPU's on the
same pictures and lists, per row, the largest difference against its
tolerance, pass or FAIL, and the time each took (the GPU's with and
without copying pictures to and from the card), with the speedup. The
first line says which card ran it and whether every row passed. **Copy**
puts the table on the clipboard, for an issue. The same check from a
terminal: `arclight gpu --check` (on macOS
`/Applications/ArclightVFX.app/Contents/MacOS/arclight gpu --check`).

## If ArclightVFX crashes

ArclightVFX saves a crash report on your computer
(`~/.local/state/arclight/crashes`; on macOS `~/Library/Logs/Arclight`)
and saves your unsaved changes to the project's autosave. **Nothing is
sent anywhere.** At the next start it asks: **View report**, **Copy** it,
or **Report on GitHub** to open a new issue filled in with it, for you to
read and submit. File names in the report read `<path>` unless you tick
**Include file names**. **Help ▸ Report a problem** opens the latest
report any time. An internal error while rendering a frame, in the 3D
view, sound or a script's call no longer stops that part of ArclightVFX: it
shows as that frame's error, and a report is saved. When GPU acceleration
was in use at the crash, the dialog offers **Turn GPU acceleration off**
(turn it back on in Preferences ▸ Performance).

## Undo

**⌘Z** undoes, **⇧⌘Z** redoes.

## Help

**F1** opens this window; **Esc** closes it. Help ▸ About shows the version,
the build, and the GPU in use (or why the CPU is).
