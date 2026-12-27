//! Lets the page take text from an input method (Chinese, Japanese, Korean,
//! dead keys): Iced's canvas cannot ask for one itself.

use super::{Action, EditorState};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, InputMethod, Layout, Shell, Widget, input_method, layout};
use iced::advanced::{mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, window};

/// The page, with an input method while it is being edited.
pub(super) struct WithInputMethod<'a> {
    pub state: &'a EditorState,
    pub page: Element<'a, Action>,
}

/// Whether text can be typed into the document now.
pub(super) fn accepts_text(editor: &EditorState) -> bool {
    editor.focused && !editor.read_only && editor.link_url.is_none()
}

/// Where the caret is, for the window of the input method.
pub(super) fn caret_area(editor: &EditorState, bounds: Rectangle) -> Option<Rectangle> {
    let (x, y, height) = editor.layout.borrow().caret(editor.sel.head)?;
    let (sx, sy) = editor.clamped_scroll();
    Some(Rectangle {
        x: bounds.x + x - sx,
        y: bounds.y + y - sy,
        width: 1.0,
        height,
    })
}

impl Widget<Action, Theme, Renderer> for WithInputMethod<'_> {
    fn tag(&self) -> tree::Tag {
        self.page.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.page.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.page.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.page.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.page.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.page.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.page
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Action>,
        viewport: &Rectangle,
    ) {
        self.page.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        if matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && accepts_text(self.state)
            && let Some(cursor) = caret_area(self.state, layout.bounds())
        {
            // The text being composed is shown in the document.
            shell.request_input_method::<String>(&InputMethod::Enabled {
                cursor,
                purpose: input_method::Purpose::Normal,
                preedit: None,
            });
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.page
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.page
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Action, Theme, Renderer>> {
        self.page
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}
