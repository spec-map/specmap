class ShelfPolicy < ApplicationPolicy
  def show? = enrollment_for(record.library)&.can_view_shelf?
  def update? = enrollment_for(record.library)&.can_edit_shelf?
  def export? = enrollment_for(record.library)&.can_export_data?
end
