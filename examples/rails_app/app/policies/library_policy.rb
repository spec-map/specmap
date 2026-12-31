class LibraryPolicy < ApplicationPolicy
  def manage? = enrollment_for(record)&.can_manage_patrons?
end
