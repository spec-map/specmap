module Admin
  class LibrariesController < ApplicationController
    def index = render(json: Library.order(:id).select(:id, :name, :plan))

    def update
      library = Library.find(params[:id])
      authorize library, :manage?
      library.update!(plan: params.require(:plan))
      render json: library
    end
  end
end
