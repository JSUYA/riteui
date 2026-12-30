# Screens as messages

Send one JSON object per line. Each has one of these keys:

{"createSurface": {"surfaceId": "main", "components": [..], "dataModel": {..}}}
{"updateComponents": {"surfaceId": "main", "components": [..]}} - adds or replaces by id
{"updateDataModel": {"surfaceId": "main", "path": "/cart/count", "value": 2}} - null deletes
{"deleteSurface": {"surfaceId": "main"}}

- Components are a flat list. Each has an "id" and a "component". Parents name children by id.
- Start at id "root". Each child has one parent. Definitions may arrive in any order.
- After the last render, run check. Supply missing ids with updateComponents, then check again.
- Use observe for ids. In act, check one fact per step before and after an action, for example
  {"steps":[{"expect":{"id":"send","enabled":true}},{"click":"send"},{"expect":{"id":"status","name":"Sent"}}]}.
  Failure stops later steps. Earlier actions still count. Check the changes before retrying.
- To change a screen, send only the components or the data that change.
- Give both path and value in updateDataModel. An empty path replaces the whole model.
- A value is written directly, or as {"@path": "/a/b"} into the data model, or as
  {"@call": "format", "args": {"text": "{n} items", "n": {"@path": "/cart/count"}}}.
- A template repeats a component for a list: "children": {"componentId": "row", "path": "/items"}.
  Inside it, paths without a leading slash start at the item: {"@path": "name"}.
- An action is {"event": {"name": "buy", "context": {"id": {"@path": "id"}}}}, sent to you, or
  {"@call": "set", "args": {"path": "/open", "value": true}}, done at once.
- Refused messages change nothing. The answer has the place of each mistake and how to fix it.

Example:
{"createSurface": {"surfaceId": "main", "dataModel": {"items": [{"id": 1, "name": "Tea"}]}, "components": [
{"id": "root", "component": "Column", "padding": 24, "spacing": 12, "children": ["title", "list"]},
{"id": "title", "component": "Text", "text": "Menu", "role": "title"},
{"id": "list", "component": "List", "weight": 1, "children": {"componentId": "row", "path": "/items"}},
{"id": "row", "component": "Button", "text": {"@path": "name"}, "on_click": {"event": {"name": "order", "context": {"id": {"@path": "id"}}}}}]}}

Widget set: default

Components use app-local control unless marked [requires:...].

## Every component

  @accessibility?: {label?: text, description?: text} - Screen reader text.
  width?: length
  height?: length
  max_width?: number
  max_height?: number
  padding?: edges - Space inside the border.
  margin?: edges - Space around the component.
  background?: color
  corner_radius?: number
  border_color?: color - A line of 1 pixel.
  opacity?: number - From 0 to 1.
  visible?: bool
  enabled?: bool - false refuses input.
  on_click?: action - Makes the component a button.
  weight?: number - Share of the free space in a Column or Row.
  align_self?: fill|start|center|end - Replaces the `align` of the parent.

## Components

Column - Children from top to bottom.
  children: [id] or template
  spacing?: number
  align?: fill|start|center|end - Horizontal position of the children.
Row - Children from start to end.
  children: [id] or template
  spacing?: number
  align?: fill|start|center|end - Vertical position of the children.
Grid - Children in equal columns, row by row.
  children: [id] or template
  columns: integer [1..=100] - Number of columns.
  spacing?: number
ScrollView - Scrolls one tall child. For many similar rows use List.
  child: id
List - Scrolls rows and builds only the visible ones. Give it a template.
  children: [id] or template
  spacing?: number
  row_height?: number - Same height for every row; faster.
PageView - One child at a time, changed by swiping.
  children: [id] or template
  page: path to integer - Number of the page, from 0.
Dialog - A window over the screen with one child. [requires:ui.overlay]
  child: id
  open: path to bool - Whether it is shown. Closing it writes false.
Text
  text: text
  role?: title|heading|body|caption - Size by purpose.
  size?: number - Replaces the size of `role`.
  color?: color
  font_weight?: light|normal|medium|semibold|bold
  text_align?: start|center|end
  max_lines?: integer - Cuts longer texts with an ellipsis.
Markdown - Formatted text.
  text: text - Markdown source.
Image
  url: text - A file or an https address.
  fit?: fit|fill|cover|center
Lottie - A vector animation that starts at once.
  url: text - A Lottie file.
  loops?: integer - -1 repeats forever.
Button
  text: text
  color?: color - Color of the text.
  font_size?: number
  on_click: action
IconButton - Give it an accessible label.
  url: text - Picture of the icon.
  icon_color?: color
  on_click: action
TextField - One line of input.
  value: path to text
  placeholder?: text
  password?: shown|hidden
  max_length?: integer
  on_change?: action
TextEditor - Several lines of input.
  value: path to text
  placeholder?: text
  on_change?: action
Switch - On or off, applied at once.
  value: path to bool
  on_change?: action
Checkbox - On or off in a form.
  text: text
  value: path to bool
  on_change?: action
RadioGroup - One of a few choices.
  value: path to text
  choices: [{value: text, label: text}]
  on_change?: action
ProgressIndicator
  value?: number - From 0 to 1. Leave it out while the length is unknown.
Chart - Give it a height.
  kind: line|area|bar
  series: [{name: text, values: [number], color?: color}]
  labels?: [text] - Names along the x axis.

## Functions for values

format(text) - Fills {name} in `text` with the other arguments.
equals(a, b) - Whether two values are the same.
not(value) - The opposite of a true or false value.
count(value) - The length of a list or text.
@index() - The position of this item in the list of its template, from 0.

## Functions for actions

set(path, value) - Changes the data model.
toast(text) - Shows a short message.
