module Libraries
  class Create
    def initialize(owner:, name:, plan: "free")
      @owner = owner
      @name = name
      @plan = plan
    end

    def call
      Library.transaction do
        library = Library.create!(name: @name, plan: @plan)
        library.enrollments.create!(user: @owner, role: :owner)
        library
      end
    end
  end
end
