"""Create Incident Contexts Table (Slice C)

Revision ID: 0003_slice_c
Revises: 0002_slice_b
Create Date: 2026-09-26 12:55:00.000000

"""
from typing import Sequence, Union
from alembic import op
import sqlalchemy as sa

revision: str = '0003_slice_c'
down_revision: Union[str, None] = '0002_slice_b'
branch_labels: Union[str, Sequence[str], None] = None
depends_on: Union[str, Sequence[str], None] = None


def upgrade() -> None:
    op.create_table(
        'incident_contexts',
        sa.Column('id', sa.String(length=64), nullable=False),
        sa.Column('incident_id', sa.String(length=32), nullable=False),
        sa.Column('context_version', sa.String(length=32), nullable=False),
        sa.Column('knowledge_version', sa.String(length=64), nullable=False),
        sa.Column('resolved_entities', sa.JSON(), nullable=False),
        sa.Column('relationships', sa.JSON(), nullable=False),
        sa.Column('relevant_facts', sa.JSON(), nullable=False),
        sa.Column('procedures', sa.JSON(), nullable=False),
        sa.Column('policies', sa.JSON(), nullable=False),
        sa.Column('people', sa.JSON(), nullable=False),
        sa.Column('assets', sa.JSON(), nullable=False),
        sa.Column('history', sa.JSON(), nullable=False),
        sa.Column('evidence', sa.JSON(), nullable=False),
        sa.Column('uncertainties', sa.JSON(), nullable=False),
        sa.Column('structured_payload', sa.JSON(), nullable=False),
        sa.Column('created_at', sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(['incident_id'], ['incidents.id'], ondelete='CASCADE'),
        sa.PrimaryKeyConstraint('id')
    )
    op.create_index(op.f('ix_incident_contexts_incident_id'), 'incident_contexts', ['incident_id'], unique=False)


def downgrade() -> None:
    op.drop_index(op.f('ix_incident_contexts_incident_id'), table_name='incident_contexts')
    op.drop_table('incident_contexts')
