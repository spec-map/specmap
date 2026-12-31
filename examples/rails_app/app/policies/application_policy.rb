class ApplicationPolicy
  attr_reader :user, :record

  def initialize(user, record)
    @user = user
    @record = record
  end

  private

  def enrollment_for(library) = user.enrollments.find_by(library: library)
end
