pub mod props {
    macro_rules! define_props {
        ($($prop:ident),* $(,)?) => {
            $(
                #[allow(non_upper_case_globals)]
                pub const $prop: () = ();
            )*
        };
    }

    define_props!(
        align_content, align_items, align_self, animation, appearance, aspect_ratio,
        backdrop_filter, background, background_color, background_image, background_position,
        background_repeat, background_size, border, border_bottom, border_collapse,
        border_color, border_left, border_radius, border_right, border_spacing, border_style,
        border_top, border_width, bottom, box_shadow, box_sizing, caret_color, clip_path,
        color, column_gap, columns, content, cursor, display, filter, flex, flex_basis,
        flex_direction, flex_flow, flex_grow, flex_shrink, flex_wrap, float, font, font_family,
        font_size, font_style, font_weight, gap, grid, grid_area, grid_auto_columns,
        grid_auto_flow, grid_auto_rows, grid_column, grid_row, grid_template,
        grid_template_areas, grid_template_columns, grid_template_rows, height, inset,
        justify_content, justify_items, justify_self, left, letter_spacing, line_height,
        list_style, margin, margin_bottom, margin_left, margin_right, margin_top, max_height,
        max_width, min_height, min_width, mix_blend_mode, object_fit, object_position,
        opacity, order, outline, outline_offset, overflow, overflow_x, overflow_y, padding,
        padding_bottom, padding_left, padding_right, padding_top, place_content, place_items,
        place_self, pointer_events, position, resize, right, row_gap, scroll_behavior,
        text_align, text_decoration, text_overflow, text_shadow, text_transform, top,
        transform, transform_origin, transition, user_select, vertical_align, visibility,
        white_space, width, word_break, z_index
    );
}

#[inline(always)]
pub const fn check_prop(_: ()) {}