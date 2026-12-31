module Api
  class ShelvesController < ApplicationController
    def index
      shelves = Shelf.where(library: current_user.libraries).to_a
      counts = Shelves::ItemsPreloader.new(shelves).counts
      render json: shelves.map { |g| { id: g.id, name: g.name, rows: counts.fetch(g.id, 0) } }
    end

    def show
      shelf = Shelf.find(params[:id])
      authorize shelf, :show?
      render json: shelf
    end

    def create
      library = current_user.libraries.find(params.require(:library_id))
      shelf = library.shelves.create!(name: params.require(:name))
      render json: shelf, status: :created
    end

    def export
      shelf = Shelf.find(params[:id])
      authorize shelf, :export?
      render plain: Shelves::Export.new(shelf).call, content_type: "text/csv"
    end
  end
end
