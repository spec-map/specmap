class ShelfItem < ApplicationRecord
  belongs_to :shelf
  validate :within_item_limit, on: :create

  private

  def within_item_limit
    return unless shelf && shelf.rows.count >= Shelf::MAX_ROWS

    errors.add(:base, I18n.t("errors.shelves.too_many_rows"))
  end
end
