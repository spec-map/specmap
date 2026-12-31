module Api
  class LibrariesController < ApplicationController
    def index = render(json: current_user.libraries.select(:id, :name, :plan))

    def create
      library = Libraries::Create.new(owner: current_user, name: params.require(:name)).call
      render json: library, status: :created
    end
  end
end
