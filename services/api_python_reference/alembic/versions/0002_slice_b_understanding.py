"""Create Incident Understandings Table (Slice B)

Revision ID: 0002_slice_b
Revises: 0001_slice_a
Create Date: 2026-09-26 12:30:00.000000

"""
from typing import Sequence, Union
from alembic import op
import sqlalchemy as sa

revision: str = '0002_slice_b'
down_revision: Union[str, None] = '0001_slice_a'
branch_labels: Union[str, Sequence[str], None] = None
depends_on: Union[str, Sequence[str], None] = None


def upgrade() -> None:
    op.create_table(
        'incident_understandings',
        sa.Column('id', sa.String(length=64), nullable=False),
        sa.Column('incident_id', sa.String(length=32), nullable=False),
        sa.Column('model_provider', sa.String(length=64), nullable=False),
        sa.Column('model_version', sa.String(length=64), nullable=False),
        sa.Column('project_id', sa.String(length=64), nullable=False),
        sa.Column('prompt_version', sa.String(length=32), nullable=False),
        sa.Column('summary', sa.Text(), nullable=False),
        sa.Column('language', sa.String(length=16), nullable=False),
        sa.Column('category_candidate', sa.String(length=64), nullable=True),
        sa.Column('issue_candidate', sa.String(length=128), nullable=True),
        sa.Column('location_candidate', sa.JSON(), nullable=False),
        sa.Column('asset_candidate', sa.JSON(), nullable=False),
        sa.Column('structured_payload', sa.JSON(), nullable=False),
        sa.Column('confidence', sa.Float(), nullable=False),
        sa.Column('created_at', sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(['incident_id'], ['incidents.id'], ondelete='CASCADE'),
        sa.PrimaryKeyConstraint('id')
    )
    op.create_index(op.f('ix_incident_understandings_category_candidate'), 'incident_understandings', ['category_candidate'], unique=False)
    op.create_index(op.f('ix_incident_understandings_incident_id'), 'incident_understandings', ['incident_id'], unique=False)


def downgrade() -> None:
    op.drop_index(op.f('ix_incident_understandings_incident_id'), table_name='incident_understandings')
    op.drop_index(op.f('ix_incident_understandings_category_candidate'), table_name='incident_understandings')
    op.drop_table('incident_understandings')
